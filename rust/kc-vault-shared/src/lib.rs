// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Shared plain library for the vault hook Rust ports.
//!
//! Two rust-anything crates cannot link each other: each generated crate
//! exports the same `PyInit__native` symbol. The helpers both ports need
//! (`pypath`, `pystr`, `pytext`, `proc`, `merge`, `gitops`, `sync`) live here
//! instead, with no PyO3 dependency, and the generated crates import them.

#![forbid(unsafe_code)]

pub mod gitops;
pub mod init_templates;
pub mod initvault;
pub mod merge;
pub mod proc;
pub mod pypath;
pub mod pystr;
pub mod pytext;
pub mod sync;
