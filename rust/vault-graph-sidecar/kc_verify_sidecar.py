# Copyright 2026 Google LLC
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

"""Live localhost parity checks for `rust/vault-graph-sidecar`.

    . rust/vault-graph-rs/record-env.sh   # venv on PATH is enough
    python3 rust/vault-graph-sidecar/kc_verify_sidecar.py --rust-bin <binary>

Starts the Python sidecar (`vault_graph.serve_vault_graph(...,
sidecar_mode=True)`) and the Rust binary side by side on ephemeral loopback
ports, sends the same HTTP requests to both, and compares status, selected
headers and body hashes (CSP/script nonces normalized). Also verifies the Rust
entrypoint resolves the vault from `KC_VAULT_PATH` like
`sidecars/vault_graph/server.py` does. Exit code 0 only when every check
agrees.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

TOKEN = "VG_SIDECAR_" + "t" * 40  # a dummy, not a secret


def free_port() -> int:
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]
    s.close()
    return port


def wait_port(port: int, timeout: float = 15.0) -> bool:
    end = time.time() + timeout
    while time.time() < end:
        try:
            socket.create_connection(("127.0.0.1", port), 0.3).close()
            return True
        except OSError:
            time.sleep(0.1)
    return False


def request(port: int, method: str, target: str, headers=None, body=None):
    s = socket.create_connection(("127.0.0.1", port), 5)
    hdr = {"Host": f"127.0.0.1:{port}"}
    if headers:
        hdr.update(headers)
    if body is not None:
        hdr.setdefault("Content-Length", str(len(body)))
    raw = f"{method} {target} HTTP/1.0\r\n" + "".join(
        f"{k}: {v}\r\n" for k, v in hdr.items()
    ) + "\r\n"
    s.sendall(raw.encode() + (body or b""))
    data = b""
    while True:
        chunk = s.recv(65536)
        if not chunk:
            break
        data += chunk
    s.close()
    head, _, payload = data.partition(b"\r\n\r\n")
    lines = head.decode("latin-1").split("\r\n")
    status = int(lines[0].split()[1])
    hs = {}
    for line in lines[1:]:
        if ":" in line:
            k, v = line.split(":", 1)
            hs[k.strip().lower()] = v.strip()
    return status, hs, payload


def normalize(status, hs, body):
    keep = {
        k: hs.get(k)
        for k in (
            "content-type",
            "x-content-type-options",
            "referrer-policy",
            "cache-control",
            "access-control-allow-origin",
            "vary",
            "access-control-allow-methods",
            "access-control-allow-headers",
            "set-cookie",
        )
    }
    csp = hs.get("content-security-policy")
    if csp:
        keep["csp"] = re.sub(r"nonce-[A-Za-z0-9_-]+", "nonce-X", csp)
    text = body
    if (keep.get("content-type") or "").startswith("text/html"):
        text = re.sub(rb'nonce="[A-Za-z0-9_-]+"', b'nonce="X"', text)
    return status, keep, hashlib.sha256(text).hexdigest(), len(text), text[:120]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--repo", default=None)
    parser.add_argument(
        "--rust-bin",
        default=os.environ.get(
            "RUST_ANYTHING_SIDECAR_BIN",
            "target/debug/vault-graph-sidecar",
        ),
    )
    opts = parser.parse_args()
    repo = Path(
        opts.repo
        or subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
    ).resolve()
    rust_bin = Path(opts.rust_bin)
    if not rust_bin.is_absolute():
        cand = repo / "rust" / "vault-graph-sidecar" / rust_bin
        rust_bin = cand if cand.exists() else (repo / rust_bin)
    if not rust_bin.exists():
        print(f"rust binary not found: {rust_bin}", file=sys.stderr)
        return 2

    home = Path(tempfile.mkdtemp())
    env = os.environ.copy()
    env["HOME"] = str(home)
    env["ANTIGRAVITY_SIDECAR_UI_TOKEN"] = TOKEN
    env.pop("VAULT_GRAPH_OWNER_TOKEN", None)
    venv_py = repo.parent / "venv" / "bin" / "python"
    py = str(venv_py if venv_py.exists() else sys.executable)

    p_py, p_rs = free_port(), free_port()
    py_proc = subprocess.Popen(
        [
            py,
            "-c",
            "import sys; sys.path.insert(0,'scripts'); import vault_graph; "
            "from pathlib import Path; "
            f"vault_graph.serve_vault_graph(Path('examples/starter-vault'), port={p_py}, sidecar_mode=True)",
        ],
        cwd=repo,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    rs_proc = subprocess.Popen(
        [str(rust_bin), "--vault", "examples/starter-vault", "--port", str(p_rs)],
        cwd=repo,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    # Entry point: no --vault, resolves via KC_VAULT_PATH like server.py.
    p_entry = free_port()
    env_entry = env.copy()
    env_entry["KC_VAULT_PATH"] = str(repo / "examples" / "starter-vault")
    entry_proc = subprocess.Popen(
        [str(rust_bin), "--port", str(p_entry)],
        cwd=repo,
        env=env_entry,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    try:
        if not (wait_port(p_py) and wait_port(p_rs) and wait_port(p_entry)):
            print("a server did not start", file=sys.stderr)
            return 2
        H = {"X-Sidecar-Token": TOKEN}
        cases = [
            ("OPTIONS /", "OPTIONS", "/", {}, None),
            ("GET / noauth", "GET", "/", {}, None),
            ("GET / badhost", "GET", "/", {"Host": "evil.example"}, None),
            ("GET /?token", "GET", "/?token=" + TOKEN, {}, None),
            ("GET / auth", "GET", "/", H, None),
            ("GET / badtoken", "GET", "/?token=wrong", {}, None),
            ("GET /api/graph", "GET", "/api/graph", H, None),
            ("GET /api/graph slim", "GET", "/api/graph?slim=1", H, None),
            ("GET /api/graph sample", "GET", "/api/graph?source=sample", H, None),
            ("GET /api/graph sample slim", "GET", "/api/graph?source=sample&slim=1", H, None),
            ("GET /api/graph noauth", "GET", "/api/graph", {}, None),
            ("GET /api/note", "GET", "/api/note?id=index.md", H, None),
            ("GET /api/note missing", "GET", "/api/note", H, None),
            ("GET /api/note unknown", "GET", "/api/note?id=nope.md", H, None),
            ("GET /api/note sample", "GET", "/api/note?id=index.md&source=sample", H, None),
            ("GET /preload.js", "GET", "/preload.js", {}, None),
            ("GET /favicon.svg", "GET", "/favicon.svg", {}, None),
            ("GET unknown", "GET", "/nope", H, None),
            (
                "POST noauth",
                "POST",
                "/api/federated-query",
                {"Content-Type": "application/json"},
                b'{"query":"bigquery"}',
            ),
            (
                "POST badctype",
                "POST",
                "/api/federated-query",
                {**H, "Content-Type": "text/plain"},
                b'{"query":"bigquery"}',
            ),
            (
                "POST fed",
                "POST",
                "/api/federated-query",
                {**H, "Content-Type": "application/json"},
                json.dumps({"query": "bigquery"}).encode(),
            ),
            (
                "POST fed token",
                "POST",
                "/api/federated-query",
                {"X-Sidecar-Token": TOKEN, "Content-Type": "application/json"},
                json.dumps(
                    {"query": "partition", "includeLocal": True, "includeCePatterns": False}
                ).encode(),
            ),
            (
                "POST badhost",
                "POST",
                "/api/federated-query",
                {"Host": "evil.example", "X-Sidecar-Token": TOKEN, "Content-Type": "application/json"},
                b"{}",
            ),
            (
                "POST sidecar404",
                "POST",
                "/_sidecar/send-message",
                {**H, "Content-Type": "application/json"},
                b"{}",
            ),
            (
                "POST ace404",
                "POST",
                "/api/ace-promote",
                {**H, "Content-Type": "application/json"},
                b"{}",
            ),
            (
                "POST cookie nocsv",
                "POST",
                "/api/federated-query",
                {"Cookie": "kc_owner_token=" + TOKEN, "Content-Type": "application/json"},
                b'{"query":"x"}',
            ),
            (
                "POST cookie csrf",
                "POST",
                "/api/federated-query",
                {
                    "Cookie": "kc_owner_token=" + TOKEN,
                    "X-KC-Request": "1",
                    "Content-Type": "application/json",
                },
                json.dumps({"query": "x"}).encode(),
            ),
        ]
        fails = 0
        for name, method, target, headers, body in cases:
            want = normalize(*request(p_py, method, target, headers, body))
            got = normalize(*request(p_rs, method, target, headers, body))
            if want != got:
                fails += 1
                print(f"FAIL  {name}")
                print(f"      python: {want[:4]} {want[4][:80]!r}")
                print(f"      rust:   {got[:4]} {got[4][:80]!r}")
            else:
                print(f"PASS  {name} ({want[0]}, {want[3]} bytes)")
        want_entry = normalize(*request(p_entry, "GET", "/api/graph", H, None))
        got_entry = normalize(*request(p_rs, "GET", "/api/graph", H, None))
        if want_entry != got_entry:
            fails += 1
            print("FAIL  entrypoint KC_VAULT_PATH default resolution")
        else:
            print("PASS  entrypoint KC_VAULT_PATH default resolution")
        print(f"\n{len(cases) + 1 - fails}/{len(cases) + 1} sidecar checks agree; {fails} failed")
        return 1 if fails else 0
    finally:
        for proc in (py_proc, rs_proc, entry_proc):
            proc.terminate()
            try:
                proc.wait(timeout=3)
            except Exception:
                proc.kill()
        shutil.rmtree(home, ignore_errors=True)


if __name__ == "__main__":
    raise SystemExit(main())
