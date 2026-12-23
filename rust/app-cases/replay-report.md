# App replay

Build: `rust/app/target/debug/knowledge-compiler`

Passed: 524/526

Fallback rate: 48.1% (253/526 cases answered by the original)

## Failing cases

### graph-export

Arguments: `vault-graph examples/starter-vault --export graph.html`

file graph.html:

```diff
  ⋮
    </div>
  
    <script>
-     const INITIAL_GRAPH_DATA = {"vaultPath": "[CWD]/examples/starter-vault", "cePatternsPath": "[CWD]/home/shared-okf-patterns", "vaultName": "starter-vault", "hasRemoteTier": false, "hasSampleVault": false, "isSampleMode": false, "isStarterVault": false, "categories": {"entity": {"label": "Entities (Services \u0026 Tech)", "color": "#4285F4", "badge": "Entity"}, "concept": {"label": "Concepts (Architecture)", "color": "#34A853", "badge": "Concept"}, "pattern": {"label": "Patterns (Heuristics)", "color": "#FBBC04", "badge": "Pattern"}, "synthesis": {"label": "Synthesis (Analyses)", "color": "#00ACC1", "badge": "Synthesis"}, "ce_pattern": {"label": "shared-okf-patterns (Sanitized Shared)", "color": "#10B981", "badge": "shared-okf-patterns"}, "remote_tier": {"label": "Remote Tier (OKF Bundles)", "color": "#A142F4", "badge": "Remote Tier"}, "source": {"label": "Sources (Ingested)", "color": "#78909C", "badge": "Source"}, "anchor": {"label": "Vault Anchors \u0026 Indexes", "color": "#EA4335", "badge": "Anchor"}, "raw": {"label": "Raw Documents (raw/)", "color": "#5F6368", "badge": "Raw"}}, "epistemicTypes": {"CORROBORATES": {"label": "CORROBORATES (Validated)", "color": "#34A853"}, "COMPLEMENTS": {"label": "COMPLEMENTS (Paired)", "color": "#4285F4"}, "EXTENDS": {"label": "EXTENDS (Specializes)", "color": "#00ACC1"}, "CONTRADICTS": {"label": "CONTRADICTS (Trade-Off)", "color": "#EA4335"}, "SUPERSEDES": {"label": "SUPERSEDES (Replaces)", "color": "#FBBC04"}, "LINKS_TO": {"label": "LINKS_TO (Wikilink)", "color": "#94a3b8"}}, "customerNames": ["Northwind", "AcmeCorp", "Fabrikam", "Contoso"], "stats": {"totalFiles": 32, "wikiNotes": 30, "totalEdges": 295, "orphanNotes": 0, "categoryCounts": {"entity": 5, "concept": 7, "pattern": 4, "synthesis": 3, "ce_pattern": 0, "remote_tier": 0, "source": 2, "anchor": 9, "raw": 2}, "edgeTypeCounts": {"CORROBORATES": 8, "COMPLEMENTS": 39, "EXTENDS": 8, "CONTRADICTS": 1, "SUPERSEDES": 2, "LINKS_TO": 237}}, "tags": [{"tag": "architecture/event-driven", "count": 6}, {"tag": "entity/product", "count": 5}, {"tag": "gcp/compute", "count": 5}, {"tag": "gcp/architecture", "count": 4}, {"tag": "gcp/data", "count": 4}, {"tag": "architecture/containers", "count": 3}, {"tag": "gcp/bigquery", "count": 3}, {"tag": "gcp/messaging", "count": 3}, {"tag": "architecture/serverless", "count": 2}, {"tag": "gcp/kubernetes", "count": 2}, {"tag": "governance/data", "count": 2}, {"tag": "anti-pattern/full-table-scan", "count": 1}, {"tag": "architecture/analytics", "count": 1}, {"tag": "architecture/observability", "count": 1}, {"tag": "bigquery/partitioning", "count": 1}, {"tag": "bigquery/storage-layout", "count": 1}, {"tag": "gcp/analytics", "count": 1}, {"tag": "gcp/databases", "count": 1}, {"tag": "gcp/observability", "count": 1}, {"tag": "gcp/operations", "count": 1}, {"tag": "gcp/postgresql", "count": 1}, {"tag": "gcp/security", "count": 1}, {"tag": "gcp/serverless", "count": 1}, {"tag": "lifecycle/deprecated", "count": 1}, {"tag": "observability/query-audit", "count": 1}, {"tag": "okf/attested-computation", "count": 1}, {"tag": "okf/teleology", "count": 1}, {"tag": "opentelemetry/context-propagation", "count": 1}, {"tag": "operations/managed-infrastructure", "count": 1}, {"tag": "pattern/distributed-tracing", "count": 1}, {"tag": "pattern/governance", "count": 1}, {"tag": "pattern/release-engineering", "count": 1}, {"tag": "pattern/reliability", "count": 1}, {"tag": "raw/design-brief", "count": 1}, {"tag": "raw/working-notes", "count": 1}, {"tag": "reliability/backpressure", "count": 1}, {"tag": "security/identity", "count": 1}, {"tag": "security/keyless", "count": 1}, {"tag": "source/design-brief", "count": 1}, {"tag": "source/working-notes", "count": 1}, {"tag": "synthesis/decision-matrix", "count": 1}, {"tag": "synthesis/production-readiness", "count": 1}, {"tag": "synthesis/serverless", "count": 1}, {"tag": "vault/anchor", "count": 1}], "nodes": [{"id": "index.md", "label": "Google Cloud Architecture Starter Vault", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 7, "outDegree": 26, "degree": 33, "pagerank": 0.1156, "isOrphan": false, "excerpt": "A clean room Open Knowledge Format ( ) vault demonstrating end to end knowledge compilation from immutable briefs into interlinked notes ready for , , and the interactive 2D/3D WebGL graph ( ). Layer 0 Anchor : Starter Vault Purpose and Teleology ( ) Wiki Dire...", "markdown": "# Google Cloud Architecture Starter Vault\n\nA clean-room **Open Knowledge Format (`OKF v0.3`)** vault demonstrating end-to-end knowledge compilation from immutable `raw/` briefs into interlinked `wiki/` notes ready for `vault-lint`, `vault-query`, and the interactive 2D/3D WebGL graph (`vault-graph`).\n\n- **Layer 0 Anchor**: [Starter Vault Purpose and Teleology](purpose.md) (`purpose.md`)\n- **Wiki Directory**: [Wiki Index](wiki/index.md) (`wiki/index.md`, OKF v0.3 §8 progressive-disclosure subdirectory indexes)\n- **Audit Log**: [Audit Log](log.md) (`log.md`)\n\n## Raw Sources (`raw/`)\n\n| Source Brief | Domain | Summary |\n| :--- | :--- | :--- |\n| [Event Analytics Platform Design Brief](raw/event-analytics-design-brief.md) | Design Brief | Illustrative design brief for a streaming event analytics platform ingesting product events through Cloud Run and Pub/Sub into partitioned BigQuery tables. |\n| [BigQuery Governance Notes](raw/bigquery-governance-notes.md) | Governance Review | Illustrative governance review working notes covering BigQuery table layout rules, scan guardrails, access control, and legacy batch table retirement. |\n\n## Source Summaries (`wiki/sources/`)\n\n| Source Summary | Domain | Summary |\n| :--- | :--- | :--- |\n| [Event Analytics Design Brief Summary](wiki/sources/Event%20Analytics%20Design%20Brief%20Summary.md) | Architecture Brief | Distilled summary of the streaming event analytics brief: Cloud Run ingest, Pub/Sub delivery, idempotent loader, GKE Autopilot sessionizer, and BigQuery storage. |\n| [BigQuery Governance Notes Summary](wiki/sources/BigQuery%20Governance%20Notes%20Summary.md) | Data Governance | Distilled summary of BigQuery governance rules (R1-R12), scan guardrails, access policies, and retirement of the legacy daily batch table. |\n\n## Entities (`wiki/entities/`)\n\n| Entity | Domain | Summary |\n| :--- | :--- | :--- |\n| [BigQuery](wiki/entities/BigQuery.md) | Data Analytics | Google Cloud's serverless data platform for SQL analytics with partitioned and clustered tables, streaming ingestion, and queryable job metadata. |\n| [Cloud PubSub](wiki/entities/Cloud%20PubSub.md) | Messaging | Asynchronous messaging service that decouples event producers from consumers through topics and push, pull, or export subscriptions. |\n| [Cloud Run](wiki/entities/Cloud%20Run.md) | Serverless Compute | Managed platform for running containers as request-driven services and run-to-completion jobs without managing servers or clusters. |\n| [Cloud SQL for PostgreSQL](wiki/entities/Cloud%20SQL%20for%20PostgreSQL.md) | Relational Database | Managed PostgreSQL service used as the transactional deduplication ledger behind an idempotent event consumer. |\n| [Google Kubernetes Engine](wiki/entities/Google%20Kubernetes%20Engine.md) | Managed Kubernetes | Managed Kubernetes service, offered in Autopilot and Standard modes, for workloads that need the full Kubernetes API. |\n\n## Core Concepts (`wiki/concepts/`)\n\n| Concept | Domain | Summary |\n| :--- | :--- | :--- |\n| [BigQuery Partitioning and Clustering](wiki/concepts/BigQuery%20Partitioning%20and%20Clustering.md) | Analytics | Table layout techniques that divide data by a partitioning column and sort storage blocks by clustering columns to reduce scanned bytes and latency. |\n| [BigQuery Partition Pruning Check](wiki/concepts/BigQuery%20Partition%20Pruning%20Check.md) | Attested Computation | OKF v0.3 SQL computation joining `INFORMATION_SCHEMA.JOBS` with `TABLE_STORAGE` to surface queries whose partition filters fail to prune. |\n| [Cloud Run Serverless Containers](wiki/concepts/Cloud%20Run%20Serverless%20Containers.md) | Compute | Request-driven container runtime for stateless services and run-to-completion jobs, scaling from zero without cluster operations. |\n| [Event-Driven PubSub Pipelines](wiki/concepts/Event-Driven%20PubSub%20Pipelines.md) | Messaging | Design principles for decoupling producers and consumers with Pub/Sub topics, push/pull delivery, ordering keys, dead-lettering, and backpressure. |\n| [GKE Autopilot](wiki/concepts/GKE%20Autopilot.md) | Kubernetes | GKE mode where Google Cloud provisions, scales, upgrades, and hardens nodes per pod request so teams operate workloads rather than VMs. |\n| [Legacy Unpartitioned Daily Batch Table](wiki/concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) | Analytics (Deprecated) | Deprecated layout (`status: deprecated`, `superseded_by` partitioned layout) where nightly batch appends force full-table scans. |\n| [Workload Identity Federation](wiki/concepts/Workload%20Identity%20Federation.md) | Security | Keyless authentication exchanging platform-issued OIDC, SAML, or Kubernetes credentials for short-lived Google Cloud tokens instead of JSON keys. |\n\n## Architectural Patterns (`wiki/patterns/`)\n\n| Pattern | Domain | Summary |\n| :--- | :--- | :--- |\n| [Idempotent Event Consumer and Dead-Letter Queue](wiki/patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) | Reliability | Pairs a transactional deduplication ledger with a dead-letter topic so at-least-once Pub/Sub delivery produces one durable effect. |\n| [OpenTelemetry Trace Propagation Across Services](wiki/patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) | Observability | Propagates one W3C `traceparent` context from HTTP ingest through Cloud Run and Pub/Sub into Cloud SQL for end-to-end Cloud Trace visibility. |\n| [Partition Filter Enforcement Guardrail](wiki/patterns/Partition%20Filter%20Enforcement%20Guardrail.md) | Governance | Enforces `require_partition_filter` on large partitioned BigQuery tables so unpruned full-table scan queries fail before execution. |\n| [Revision Traffic Splitting and Canary Rollback](wiki/patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) | Delivery | Deploys new Cloud Run revisions at zero traffic, shifts requests in stepped holds, and routes traffic back to the last good revision when health signals leave the SLO. |\n\n## Synthesis (`wiki/synthesis/`)\n\n| Synthesis | Domain | Summary |\n| :--- | :--- | :--- |\n| [Google Cloud Serverless Analytics Reference](wiki/synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md) | Reference Architecture | End-to-end streaming analytics blueprint connecting Cloud Run, Pub/Sub, GKE Autopilot, Cloud SQL for PostgreSQL, and partitioned BigQuery. |\n| [Cloud Run vs GKE Autopilot Decision Matrix](wiki/synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) | Decision Matrix | Criteria and illustrative workload mix for placing containerized services on Cloud Run versus GKE Autopilot. |\n| [Production Readiness and Observability Checklist](wiki/synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) | Operations | Five ordered launch gates covering keyless identity, end-to-end tracing, canary rollouts, duplicate-safe consumers, and bounded scans. |", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -56.36, "y": -70.52, "z": 98.54}, {"id": "log.md", "label": "log", "baseName": "log", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 2, "outDegree": 0, "degree": 2, "pagerank": 0.0117, "isOrphan": false, "excerpt": "migrate Upgraded the starter vault for full OKF v0.3 interoperability: rewrote all inter note links to RFC 3986 encoded relative Markdown links, added frontmatter free and progressive disclosure indexes (OKF v0.3 §8), and namespaced typed epistemic frontmatter...", "markdown": "# Audit Log\n\n## [..]\n\n- **migrate** | Upgraded the starter vault for full OKF v0.3 interoperability: rewrote all inter-note links to RFC 3986 `%20`-encoded relative Markdown links, added frontmatter-free `wiki/index.md` and `wiki/*/index.md` progressive-disclosure indexes (OKF v0.3 §8), and namespaced typed epistemic frontmatter keys under `x-kc-*` (OKF v0.3 §4.1); verified 0 errors, 0 warnings, and 0 info with the upstream OKF v0.3 validator (`--strict`).\n- **ingest** | Added two illustrative `raw/` sources (`Event Analytics Platform Design Brief` and `BigQuery Governance Notes`) and compiled `wiki/sources/` summaries.\n- **compile** | Expanded the starter vault to 21 OKF v0.3 wiki notes across `wiki/sources/` (2), `wiki/entities/` (5), `wiki/concepts/` (7, including `Attested Computation` and `status: deprecated` + `superseded_by`), `wiki/patterns/` (4), and `wiki/synthesis/` (3) with inline Mermaid diagrams and GFM tables.\n- **curate** | Created Layer 0 `purpose.md` teleology anchor, synchronized `index.md` across all 21 wiki notes and 2 raw sources, and verified strict OKF v0.3 conformance with `vault_lint.py` and the OKF v0.3 reference validator.\n\n## [..]\n\n- **init** | Scaffolded clean-room OKF v0.3 starter vault with initial `index.md`, `log.md`, 4 core reference concepts (including an Attested Computation), and 1 architecture synthesis note.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 48.77, "y": -92.31, "z": -65.14}, {"id": "purpose.md", "label": "Starter Vault Purpose and Teleology", "baseName": "purpose", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "teleology", "status": "stable", "updated": "", "tags": ["okf/teleology", "gcp/architecture", "vault/anchor"], "aliases": [], "inDegree": 1, "outDegree": 7, "degree": 8, "pagerank": 0.0, "isOrphan": false, "excerpt": "This Layer 0 anchor defines the scope and organizing questions for the Google Cloud Architecture Starter Vault , an illustrative clean room Open Knowledge Format ( ) bundle shipped with . The vault compiles two immutable briefs (Event Analytics Platform Design...", "markdown": "# Starter Vault Purpose and Teleology\n\nThis Layer 0 anchor defines the scope and organizing questions for the **Google Cloud Architecture Starter Vault**, an illustrative clean-room **Open Knowledge Format (`OKF v0.3`)** bundle shipped with `knowledge-compiler`.\n\n## Scope and Organizing Questions\n\nThe vault compiles two immutable `raw/` briefs ([Event Analytics Platform Design Brief](raw/event-analytics-design-brief.md) and [BigQuery Governance Notes](raw/bigquery-governance-notes.md)) into a 21-note `wiki/` knowledge graph designed to answer three architectural questions:\n\n1. **How do serverless ingestion, asynchronous delivery, stateful processing, and analytical storage compose cleanly?** Synthesized in [Google Cloud Serverless Analytics Reference](wiki/synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md).\n2. **When should a containerized service run on Cloud Run versus GKE Autopilot?** Synthesized in [Cloud Run vs GKE Autopilot Decision Matrix](wiki/synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md).\n3. **Which identity, observability, rollout, idempotency, and scan controls gate production launch?** Synthesized in [Production Readiness and Observability Checklist](wiki/synthesis/Production%20Readiness%20and%20Observability%20Checklist.md).\n\n## Layer Structure\n\n- **Layer 0 (Anchors)**: [Master Index](index.md), `purpose.md`, and [Audit Log](log.md) (`log.md` maintains reverse-chronological `## YYYY-MM-DD` entries with zero frontmatter per OKF v0.3 Section 9).\n- **Layer 1 (`raw/`)**: Immutable source briefs preserved verbatim as the factual baseline.\n- **Layer 2 (`wiki/`)**: Compiled `sources/` (2), `entities/` (5), `concepts/` (7, covering `Attested Computation` and `status: deprecated` + `superseded_by`), `patterns/` (4), and `synthesis/` (3), connected via OKF v0.3 standard relative Markdown links and namespaced `x-kc-*` 5-way typed epistemic edges (`x-kc-corroborates`, `x-kc-complements`, `x-kc-extends`, `x-kc-contradicts`, `x-kc-supersedes`).", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -16.94, "y": 97.02, "z": 110.52}, {"id": "wiki/index.md", "label": "Wiki Index", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 6, "outDegree": 6, "degree": 12, "pagerank": 0.0852, "isOrphan": false, "excerpt": "Compiled knowledge directory for this OKF v0.3 bundle (see Master Index). Core Concepts: 7 notes in . Entities: 5 notes in . Architectural Patterns: 4 notes in . Source Summaries: 2 notes in . Synthesis: 3 notes in .", "markdown": "# Wiki Index\n\nCompiled knowledge directory for this OKF v0.3 bundle (see [Master Index](../index.md)).\n\n## Sections\n\n- [Core Concepts](concepts/index.md): 7 notes in `wiki/concepts/`.\n- [Entities](entities/index.md): 5 notes in `wiki/entities/`.\n- [Architectural Patterns](patterns/index.md): 4 notes in `wiki/patterns/`.\n- [Source Summaries](sources/index.md): 2 notes in `wiki/sources/`.\n- [Synthesis](synthesis/index.md): 3 notes in `wiki/synthesis/`.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 45.68, "y": 114.39, "z": -46.6}, {"id": "wiki/sources/BigQuery Governance Notes Summary.md", "label": "BigQuery Governance Notes Summary", "baseName": "BigQuery Governance Notes Summary", "group": "source", "color": "#78909C", "badge": "Source", "type": "source-summary", "status": "stable", "updated": "", "tags": ["source/working-notes", "gcp/bigquery", "governance/data"], "aliases": [], "inDegree": 10, "outDegree": 10, "degree": 20, "pagerank": 0.562, "isOrphan": false, "excerpt": "Distilled from BigQuery Governance Notes, working notes from a data platform governance review.[^governance notes] Slow dashboards and unclear access to user level columns had one root cause: a three year old unpartitioned table that every query read in full. ...", "markdown": "# BigQuery Governance Notes Summary\n\nDistilled from [BigQuery Governance Notes](../../raw/bigquery-governance-notes.md), working notes from a data platform governance review.[^governance-notes]\n\n## Thesis\n\nSlow dashboards and unclear access to user-level columns had one root cause: a three-year-old unpartitioned table that every query read in full. The notes deprecate that table and set twelve rules so that its replacement stays efficient to query and simple to audit.[^governance-notes]\n\n## Key Takeaways\n\n- **Deprecate, do not patch**: The nightly-appended table is retired in favor of a day-partitioned table fed by streaming. See [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) for the old design and [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) for the layout that replaces it.\n- **Make the efficient query the only query**: Partitioned tables require a partition filter, so a query without one fails and scans nothing. See [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md).\n- **Verify, do not assume**: A weekly check over job metadata lists the heaviest queries against the events table. See [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md).\n- **Groups and tags, not individuals**: Access is granted to groups at dataset level, personal columns carry policy tags, and tenant-facing reports read through row-level policies.\n- **Keyless pipelines**: Writers authenticate with the identity attached to their runtime. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Rules by Theme\n\n| Theme | Rules | What they require |\n| :--- | :--- | :--- |\n| Table layout | R1 to R4 | Partition on the most-filtered date column (daily by default), cluster on up to four columns in filter order, require a partition filter, expire raw event partitions after 400 days |\n| Scan guardrails | R5 to R7 | A maximum bytes billed value on scheduled and dashboard queries, daily query quotas per project and per user, a weekly pruning check over the last 7 days of jobs |\n| Access control | R8 to R11 | Group grants at dataset level, policy tags on `user_id`, `ip_address`, and `email`, row-level policies on `tenant_id`, no service account keys |\n| Attribution | R12 | `team`, `env`, and `data_domain` labels on datasets and query jobs |\n\n## Retirement Plan for the Legacy Table\n\n1. Backfill history into the partitioned table.\n2. Repoint dashboards to a compatibility view over the new table. Every query now has to carry a date filter.\n3. Run both tables side by side for 30 days and compare daily row counts.\n4. Stop the nightly load, then delete the legacy table.\n\n## Relationship to the Design Brief\n\nThe [Event Analytics Design Brief Summary](Event%20Analytics%20Design%20Brief%20Summary.md) specifies the partitioned events table from the pipeline side: day partitions on `event_ts`, clustering by tenant and event type, and a 400-day expiry. These notes extend that specification with the rules that govern the table once it exists: who can read which columns, how scans are capped, and how pruning is verified.[^governance-notes] The two sources agree on every setting they both mention.\n\n## Open Items\n\n- Should the pruning check block a deployment, or only report?\n- Does the short-lived `sandbox` dataset need the partition filter rule?\n- Who owns the policy tag taxonomy?\n\n## Where This Source Is Used\n\n- Entity: [BigQuery](../entities/BigQuery.md)\n- Concepts: [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md), [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md)\n- Pattern: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 115.4, "y": 202.64, "z": 99.14}, {"id": "wiki/sources/Event Analytics Design Brief Summary.md", "label": "Event Analytics Design Brief Summary", "baseName": "Event Analytics Design Brief Summary", "group": "source", "color": "#78909C", "badge": "Source", "type": "source-summary", "status": "stable", "updated": "", "tags": ["source/design-brief", "gcp/architecture", "architecture/event-driven"], "aliases": [], "inDegree": 19, "outDegree": 17, "degree": 36, "pagerank": 1.0, "isOrphan": false, "excerpt": "Distilled from Event Analytics Platform Design Brief, a pre implementation brief written by a cloud platform team.[^design brief] Replace a nightly batch copy with a streaming path so that a product event becomes queryable within a minute, and store events in ...", "markdown": "# Event Analytics Design Brief Summary\n\nDistilled from [Event Analytics Platform Design Brief](../../raw/event-analytics-design-brief.md), a pre-implementation brief written by a cloud platform team.[^design-brief]\n\n## Thesis\n\nReplace a nightly batch copy with a streaming path so that a product event becomes queryable within a minute, and store events in a layout where a query reads only the days it asks for. The brief accepts at-least-once delivery and makes it safe with an idempotency key. It does not try to guarantee exactly-once processing across every hop.[^design-brief]\n\n## Key Takeaways\n\n- **Acknowledge after durability**: The ingest API on [Cloud Run](../entities/Cloud%20Run.md) returns success only after [Pub/Sub](../entities/Cloud%20PubSub.md) has accepted the message. The no-loss goal rests on that ordering.\n- **One topic, two delivery modes**: A push subscription drives a stateless loader. A pull subscription with ordering keys feeds a stateful sessionizer. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n- **Idempotency over exactly-once**: The loader deduplicates on `event_id` with a ledger table in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), and messages that keep failing move to a dead-letter topic after five attempts. See [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Runtime by workload shape**: Stateless, request-driven components run on Cloud Run. The stateful, backlog-scaled sessionizer runs on [GKE Autopilot](../concepts/GKE%20Autopilot.md). See [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md).\n- **Storage that prunes**: The events table in [BigQuery](../entities/BigQuery.md) is partitioned by day, clustered by tenant and event type, and rejects queries that lack a partition filter. See [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md).\n- **No keys anywhere**: Every hop authenticates with an attached or federated identity. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Staged rollout**: A new revision takes 5, 25, 50, then 100 percent of traffic, and traffic returns to the previous revision if an objective is breached. See [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **One trace end to end**: Trace context travels in message attributes from the HTTP request to the warehouse write. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Component Map\n\n| Component | Runtime | Delivery | Why it runs there |\n| :--- | :--- | :--- | :--- |\n| Ingest API | [Cloud Run](../entities/Cloud%20Run.md) | HTTPS in, publish out | Stateless and bursty; scales to zero overnight |\n| Loader | [Cloud Run](../entities/Cloud%20Run.md) | Push subscription | One request per message; scales with delivery rate |\n| Sessionizer | [GKE](../entities/Google%20Kubernetes%20Engine.md) in [Autopilot](../concepts/GKE%20Autopilot.md) mode | Pull subscription with ordering keys | Holds session state in memory; scales on backlog |\n| Event store | [BigQuery](../entities/BigQuery.md) | Storage Write API appends | Day partitions, clustered by tenant and event type |\n| Deduplication ledger | [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | IAM-authenticated SQL connection | Primary key on `event_id` |\n\n## Targets Stated in the Brief\n\n| Goal | Target | Mechanism |\n| :--- | :--- | :--- |\n| Freshness | 95th percentile under 60 seconds from accepted request to queryable row | Streaming delivery and Storage Write API appends |\n| Durability | No loss after a success response | Publish is acknowledged before the API responds |\n| Burst tolerance | 5,000 events per second sustained, 10x bursts for up to 15 minutes | The topic buffers while consumers scale out |\n| Duplicates | At-least-once delivery, duplicates removable by `event_id` | Ledger lookup plus a deduplicating view |\n| Identity | No exported service account keys | Attached and federated identities |\n| Traceability | One trace per event | W3C trace context in message attributes |\n\n## How the Loader Stays Idempotent\n\n1. Look up the message's `event_id` in the ledger. If it is there, acknowledge and stop.\n2. Append the row to BigQuery.\n3. Insert the `event_id` into the ledger.\n4. Return a success status, which acknowledges the message.\n\nA crash between steps 2 and 3 can still leave a duplicate row. The brief accepts that window and points exact-count consumers at a view that keeps one row per `event_id`.[^design-brief]\n\n## Open Questions Carried Forward\n\n- **Connection pressure**: Scale-out of the loader multiplies PostgreSQL connections. The brief caps the instance count and keeps pools small.\n- **Hot ordering keys**: Publish throughput per ordering key is limited, so one very active session could lag. A load test is pending.\n- **Exactly-once delivery**: Would enabling it on the pull subscription remove the need for application-level deduplication in the sessionizer?\n- **BigQuery subscription**: Could a subscription that writes directly to BigQuery replace the loader for the raw table?\n- **Cloud Run worker pools**: Not evaluated. If they meet the sessionizer's state and scaling needs, the runtime decision should be revisited.\n\n## Where This Source Is Used\n\n- Entities: [Cloud Run](../entities/Cloud%20Run.md), [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md), [Cloud PubSub](../entities/Cloud%20PubSub.md), [BigQuery](../entities/BigQuery.md), [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- Companion source: [BigQuery Governance Notes Summary](BigQuery%20Governance%20Notes%20Summary.md) sets the storage rules that this brief assumes.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -109.19, "y": 186.26, "z": 62.81}, {"id": "wiki/sources/index.md", "label": "Source Summaries", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 1, "outDegree": 4, "degree": 5, "pagerank": 0.0188, "isOrphan": false, "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery Governance Notes Summary: Summary of data platform governance notes for BigQuery: partitioning and clustering rules, scan guardrails, access control, and the retirement of a legacy unp...", "markdown": "# Source Summaries\n\nOKF v0.3 subdirectory index for `wiki/sources/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery Governance Notes Summary](BigQuery%20Governance%20Notes%20Summary.md): Summary of data platform governance notes for BigQuery: partitioning and clustering rules, scan guardrails, access control, and the retirement of a legacy unpartitioned batch table.\n- [Event Analytics Design Brief Summary](Event%20Analytics%20Design%20Brief%20Summary.md): Summary of a design brief for a streaming event analytics platform: Cloud Run ingestion, Pub/Sub delivery, an idempotent loader, a stateful sessionizer on GKE Autopilot, and day-partitioned BigQuery storage.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 95.2, "y": 47.41, "z": -9.67}, {"id": "wiki/entities/BigQuery.md", "label": "BigQuery", "baseName": "BigQuery", "group": "entity", "color": "#4285F4", "badge": "Entity", "type": "entity", "status": "stable", "updated": "", "tags": ["gcp/analytics", "gcp/bigquery", "entity/product"], "aliases": [], "inDegree": 17, "outDegree": 12, "degree": 29, "pagerank": 0.9249, "isOrphan": false, "excerpt": "BigQuery is Google Cloud's fully managed data platform for analytics. Its serverless architecture lets you query data with SQL without managing infrastructure, and its compute and storage layers are separate, so each can allocate resources without affecting th...", "markdown": "# BigQuery\n\n**BigQuery** is Google Cloud's fully managed data platform for analytics. Its serverless architecture lets you query data with SQL without managing infrastructure, and its compute and storage layers are separate, so each can allocate resources without affecting the other.[^bq-overview]\n\n## Key Capabilities\n\n- **Partitioned tables**: A table can be divided into partitions by a time-unit column, by ingestion time, or by an integer range. When a query filters on the partitioning column, BigQuery scans the matching partitions and skips the rest, a process called pruning.[^bq-partitioned-tables]\n- **Clustered tables**: Data is sorted in storage blocks by up to four clustering columns, so queries that filter or aggregate on those columns scan only the relevant blocks. The order of the columns matters.[^bq-clustered-tables]\n- **Streaming ingestion**: The Storage Write API appends rows over a streaming connection. Its default stream gives at-least-once semantics, and application-created streams add exactly-once writes through stream offsets.[^bq-write-api]\n- **Job metadata as data**: The `INFORMATION_SCHEMA.JOBS` view returns one row per job, including the submitting user and the bytes processed, and keeps 180 days of history.[^bq-jobs-view]\n- **Access control with IAM**: Roles can be granted on projects, datasets, tables, and views.[^bq-access-control]\n\n## Role in the Reference Architecture\n\nBigQuery is the analytical store in the design brief and the subject of the governance notes. The settings below come from those two sources.[^design-brief][^governance-notes]\n\n| Decision | Setting | Stated in |\n| :--- | :--- | :--- |\n| Partitioning | Daily, on `event_ts` | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Clustering | `tenant_id`, then `event_type` | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Ingestion | Storage Write API appends from the loader | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Partition filter | Required on every partitioned table in the `analytics` dataset | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n| Retention | Raw event partitions expire after 400 days | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n| Verification | Weekly pruning check over the last 7 days of jobs | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n\nThree notes build on this table layout. [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) explains it, [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) enforces it, and [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures whether queries benefit from it. The table it replaces is described in [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md).\n\n## Operating Notes\n\n- **Expect duplicates upstream**: Delivery into the events table is at-least-once. Consumers that need exact counts read through a view that keeps one row per `event_id`.[^design-brief] See [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Grant to groups, write as services**: Analysts read through group grants at dataset level, and only pipeline service accounts can write.[^governance-notes]\n- **Protect personal columns**: The governance notes put policy tags on user-level columns and row-level policies on tenant-facing reports.[^governance-notes]\n- **Label for attribution**: Datasets and query jobs carry `team`, `env`, and `data_domain` labels, so the job history can be grouped by owner.[^governance-notes]\n- **Know the upstream path**: Events reach BigQuery from [Pub/Sub](Cloud%20PubSub.md) through a loader on [Cloud Run](Cloud%20Run.md). See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n\n## Related Notes\n\n- Concepts: [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md), [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md)\n- Pattern: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- Sources: [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md), [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -334.22, "y": -118.98, "z": -40.75}, {"id": "wiki/entities/Cloud PubSub.md", "label": "Cloud PubSub", "baseName": "Cloud PubSub", "group": "entity", "color": "#4285F4", "badge": "Entity", "type": "entity", "status": "stable", "updated": "", "tags": ["gcp/messaging", "architecture/event-driven", "entity/product"], "aliases": [], "inDegree": 14, "outDegree": 10, "degree": 24, "pagerank": 0.6799, "isOrphan": false, "excerpt": "Pub/Sub is Google Cloud's asynchronous messaging service. It decouples the services that produce messages from the services that process them: publishers send messages to a topic, and subscribers receive them through subscriptions.[^pubsub overview] The produc...", "markdown": "# Cloud PubSub\n\n**Pub/Sub** is Google Cloud's asynchronous messaging service. It decouples the services that produce messages from the services that process them: publishers send messages to a topic, and subscribers receive them through subscriptions.[^pubsub-overview] The product name is written Pub/Sub. This note is titled `Cloud PubSub` only because a file name cannot contain a slash.\n\n## Delivery Model\n\nA subscription's type decides how messages reach the consumer.[^pubsub-subscriptions]\n\n| Subscription type | How messages arrive | Consumer in the design brief |\n| :--- | :--- | :--- |\n| Push | Pub/Sub sends each message as an HTTPS request to a configured endpoint | Loader on [Cloud Run](Cloud%20Run.md) |\n| Pull | The subscriber client requests messages from Pub/Sub | Sessionizer on [GKE](Google%20Kubernetes%20Engine.md) |\n| Export | Pub/Sub writes messages directly to a destination such as a [BigQuery](BigQuery.md) table | Considered, not adopted |\n\nWith push delivery, the endpoint acknowledges a message by returning an HTTP success status. Any other response tells Pub/Sub to send the message again.[^pubsub-push]\n\n## Key Capabilities\n\n- **At-least-once by default**: Every subscription type delivers each message at least once, with no ordering guarantee unless you enable one. Consumers have to tolerate duplicates.[^pubsub-subscriptions]\n- **Ordering keys**: When ordering is enabled on a subscription, messages that share an ordering key and are published in the same region arrive in the order they were published. Publish throughput per ordering key is limited.[^pubsub-ordering]\n- **Dead-letter topics**: After a configured maximum number of delivery attempts (between 5 and 100), Pub/Sub forwards the message to a separate topic. The count is approximate, so treat it as a threshold and not an exact promise.[^pubsub-dead-letter]\n- **Exactly-once delivery**: Pull subscriptions can enable exactly-once delivery within a cloud region. Push and export subscriptions do not support it.[^pubsub-exactly-once]\n- **Replay**: Seeking a subscription to a snapshot or a timestamp replays previously acknowledged messages or purges a backlog in bulk.[^pubsub-replay]\n\n## Role in the Reference Architecture\n\nIn the design brief, Pub/Sub is the durable buffer between the ingest API and its consumers.[^design-brief]\n\n- **One topic, two subscriptions**: `events-raw` feeds a push subscription for the loader and a pull subscription, ordered by session ID, for the sessionizer.\n- **Success means published**: The ingest API returns a success status only after the publish call is acknowledged. The no-loss goal rests on this.\n- **Five attempts, then aside**: Both subscriptions forward a message to a dead-letter topic after five failed deliveries, and a separate subscription keeps those messages for inspection and replay.\n- **Trace context in attributes**: The publisher copies W3C trace context into message attributes so consumers can continue the trace. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\nThe trade-offs between push and pull are covered in [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md). The consumer-side contract is covered in [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n\n## Operating Notes\n\n- **Design for redelivery first**: The brief relies on an idempotency key and leaves exactly-once delivery as an open question for the pull subscription.[^design-brief]\n- **Keep ordering keys fine-grained**: A key that carries too much traffic becomes a bottleneck. The brief flags hot keys as a risk that needs a load test.[^design-brief]\n- **Watch the dead-letter topic**: Messages that land there are the ones the pipeline could not process. See [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md).\n- **Publish and subscribe without keys**: Publishers and subscribers authenticate with runtime identities. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Related Notes\n\n- Concept: [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md)\n- Pattern: [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -221.13, "y": -215.03, "z": 79.55}, {"id": "wiki/entities/Cloud Run.md", "label": "Cloud Run", "baseName": "Cloud Run", "group": "entity", "color": "#4285F4", "badge": "Entity", "type": "entity", "status": "stable", "updated": "", "tags": ["gcp/compute", "gcp/serverless", "entity/product"], "aliases": [], "inDegree": 16, "outDegree": 14, "degree": 30, "pagerank": 0.8023, "isOrphan": false, "excerpt": "Cloud Run is a managed compute platform that runs containers without requiring you to create a cluster or manage infrastructure. The resource types this vault refers to are services , which respond to HTTP requests and events, and jobs , which run tasks to com...", "markdown": "# Cloud Run\n\n**Cloud Run** is a managed compute platform that runs containers without requiring you to create a cluster or manage infrastructure. The resource types this vault refers to are *services*, which respond to HTTP requests and events, and *jobs*, which run tasks to completion. Cloud Run also offers worker pools for always-on, pull-based background work.[^run-overview]\n\n## Key Capabilities\n\n- **Request-driven autoscaling**: A service adds container instances as load rises and removes them as it falls, down to zero when the service is idle. Minimum and maximum instance limits bound that range.[^run-autoscaling]\n- **Concurrency per instance**: One instance can serve many requests at the same time. The limit is configurable up to 1,000 concurrent requests per instance.[^run-concurrency]\n- **Revisions and traffic control**: You choose which revisions receive traffic and in what percentages. That one mechanism covers gradual rollouts, traffic splits, and rollbacks.[^run-rollouts]\n- **Per-service identity**: Each service runs as a service account. Client libraries fetch short-lived access tokens for it from the instance metadata server, so no key file ships with the container.[^run-identity]\n- **Event delivery over HTTP**: A Pub/Sub push subscription can call a Cloud Run service directly, which turns an ordinary HTTP handler into an event consumer.[^run-pubsub]\n\n## Role in the Reference Architecture\n\nIn the event analytics design brief, two of the three components run on Cloud Run.[^design-brief]\n\n| Component | Trigger | Scales with | Related pattern |\n| :--- | :--- | :--- | :--- |\n| Ingest API | HTTPS requests from clients | Request concurrency | [Canary rollout](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Loader | Push delivery from [Pub/Sub](Cloud%20PubSub.md) | Delivery rate | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n\nThe brief keeps two ingest instances warm during business hours and lets the service scale to zero overnight. The third component, a stateful sessionizer, runs on [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md) instead. The brief's rule is to start on Cloud Run and move a component only when it needs something Cloud Run does not offer for that workload shape. [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) generalizes that rule.\n\n## Operating Notes\n\n- **Keep services stateless**: Idle instances can be removed at any time, so anything that must survive belongs in an external store such as [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](BigQuery.md).\n- **Protect downstream limits**: Fast scale-out multiplies database connections. The brief caps the loader's maximum instance count and keeps a small connection pool per instance.[^design-brief]\n- **Acknowledge after the work is durable**: For push delivery, the HTTP status is the acknowledgement. Return success only once the write has succeeded. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n- **Roll out in steps**: The brief moves traffic to a new revision at 5, 25, 50, and 100 percent, with a hold at each step.[^design-brief] See [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Continue the trace**: Pass the incoming trace context on every outbound call. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n- **Stay keyless**: The attached service identity is one case of the model described in [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Related Notes\n\n- Concept: [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -170.31, "y": -189.6, "z": 124.25}, {"id": "wiki/entities/Cloud SQL for PostgreSQL.md", "label": "Cloud SQL for PostgreSQL", "baseName": "Cloud SQL for PostgreSQL", "group": "entity", "color": "#4285F4", "badge": "Entity", "type": "entity", "status": "stable", "updated": "", "tags": ["gcp/databases", "gcp/postgresql", "entity/product"], "aliases": [], "inDegree": 14, "outDegree": 9, "degree": 23, "pagerank": 0.6636, "isOrphan": false, "excerpt": "Cloud SQL for PostgreSQL is Cloud SQL, Google Cloud's fully managed relational database service, running the PostgreSQL database engine. The service takes over database administration tasks, and applications connect with standard PostgreSQL clients.[^sql overv...", "markdown": "# Cloud SQL for PostgreSQL\n\n**Cloud SQL for PostgreSQL** is Cloud SQL, Google Cloud's fully managed relational database service, running the PostgreSQL database engine. The service takes over database administration tasks, and applications connect with standard PostgreSQL clients.[^sql-overview]\n\n## Key Capabilities\n\n- **High availability**: An instance configured for high availability is a regional instance with a primary and a standby in two zones. Every write is replicated synchronously to disks in both zones before the transaction is reported as committed.[^sql-ha]\n- **IAM database authentication**: A user or service account can sign in with an IAM access token in place of a database password.[^sql-iam-auth]\n- **Authorized, encrypted connections**: The Cloud SQL Auth Proxy uses IAM permissions to decide who can connect and encrypts the connection, with no need for authorized networks or manual SSL configuration.[^sql-auth-proxy]\n- **Documented paths from both runtimes**: Cloud Run and GKE each have a supported way to connect.[^sql-connect-run][^sql-connect-gke]\n\n## Role in the Reference Architecture\n\nIn the design brief, Cloud SQL for PostgreSQL holds the `processed_events` ledger that makes the loader idempotent. The ledger has a primary key on `event_id`.[^design-brief]\n\n| Step | Loader action | Effect |\n| :--- | :--- | :--- |\n| 1 | Look up the message's `event_id` in the ledger | If present, acknowledge and stop |\n| 2 | Append the row to [BigQuery](BigQuery.md) | The event becomes queryable |\n| 3 | Insert the `event_id` into the ledger | Later redeliveries are recognized |\n| 4 | Return success to [Pub/Sub](Cloud%20PubSub.md) | The message is acknowledged |\n\nA crash between steps 2 and 3 can leave a duplicate row. The brief accepts that window and handles it with a deduplicating view. [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) describes the general pattern.\n\nThe loader signs in with IAM database authentication, so the path from [Cloud Run](Cloud%20Run.md) to the database holds no stored password and no key file.[^design-brief] See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Operating Notes\n\n- **Respect connection limits**: Cloud SQL limits the number of concurrent connections, and every connection uses resources on both sides. Compute that scales out quickly can hit the limit, so the brief caps the loader's instance count and keeps a small pool per instance.[^sql-connections][^design-brief]\n- **Connect from GKE with a sidecar**: On [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md), the recommended setup runs the Auth Proxy as a sidecar container in the application's pod and supplies its identity through workload identity, not a key file.[^sql-connect-gke]\n- **Keep analytics elsewhere**: The ledger serves small, transactional lookups. Analytical queries over events belong in [BigQuery](BigQuery.md).\n\n## Related Notes\n\n- Pattern: [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- Concept: [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -221.15, "y": -232.11, "z": -41.1}, {"id": "wiki/entities/Google Kubernetes Engine.md", "label": "Google Kubernetes Engine", "baseName": "Google Kubernetes Engine", "group": "entity", "color": "#4285F4", "badge": "Entity", "type": "entity", "status": "stable", "updated": "", "tags": ["gcp/compute", "gcp/kubernetes", "entity/product"], "aliases": [], "inDegree": 10, "outDegree": 12, "degree": 22, "pagerank": 0.4704, "isOrphan": false, "excerpt": "Google Kubernetes Engine (GKE) is Google Cloud's managed Kubernetes service. Google operates the cluster control plane, and you deploy workloads through the standard Kubernetes API.[^gke overview] Aspect Autopilot Standard : : : Node management Google provisio...", "markdown": "# Google Kubernetes Engine\n\n**Google Kubernetes Engine (GKE)** is Google Cloud's managed Kubernetes service. Google operates the cluster control plane, and you deploy workloads through the standard Kubernetes API.[^gke-overview]\n\n## Modes of Operation\n\n| Aspect | Autopilot | Standard |\n| :--- | :--- | :--- |\n| Node management | Google provisions, scales, and upgrades nodes | You create and manage node pools |\n| What you configure | Pod specifications and resource requests | Pods, plus node machine types and scaling |\n| Baseline configuration | Google's best practices applied by default | Chosen by the cluster operator |\n| Typical fit | Teams that want Kubernetes APIs without node operations | Workloads that need manual control of nodes |\n\nAutopilot is the recommended way to use GKE.[^gke-autopilot] The mode is covered in depth in [GKE Autopilot](../concepts/GKE%20Autopilot.md).\n\n## Key Capabilities\n\n- **Managed upgrades**: A cluster enrolls in a release channel (Rapid, Regular, Stable, or Extended) and receives Kubernetes versions at the pace that channel defines.[^gke-release-channels]\n- **Autoscaling on workload signals**: Horizontal Pod autoscaling changes the replica count in response to CPU, memory, custom metrics, or external metrics such as the backlog of a message subscription.[^gke-hpa]\n- **Keyless workload identity**: Workload Identity Federation for GKE lets IAM policies grant Kubernetes workloads access to Google Cloud APIs without service account key files. It applies the model in [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) to pods inside a cluster.[^gke-workload-identity]\n- **Full Kubernetes surface**: Deployments, StatefulSets, Jobs, and custom resources work as they do on any Kubernetes cluster.[^gke-overview]\n\n## Role in the Reference Architecture\n\nThe design brief runs one component on GKE: the sessionizer, deployed to an Autopilot cluster.[^design-brief] Three properties moved it off [Cloud Run](Cloud%20Run.md):\n\n1. It holds open sessions in memory between messages.\n2. It keeps a long-lived streaming pull connection to [Pub/Sub](Cloud%20PubSub.md) and does not receive one HTTP request per message.\n3. It scales on subscription backlog, not on request rate.\n\nThe brief also records an open question: Cloud Run worker pools were not evaluated, and the decision should be revisited if they meet the same needs.[^design-brief] [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) compares the two runtimes criterion by criterion.\n\n## Operating Notes\n\n- **Size from measurements**: In Autopilot mode you configure resource requests, not nodes, so requests that match real usage matter more than they do when spare node capacity hides a bad estimate.\n- **Shut down cleanly**: On a termination signal, a pull subscriber should stop receiving, finish in-flight messages, and acknowledge them. Anything left unacknowledged is delivered again. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) and [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Reach databases without keys**: Pods connect to [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md) with their workload identity.\n- **Continue the trace**: Pull consumers read trace context from message attributes. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Related Notes\n\n- Concepts: [GKE Autopilot](../concepts/GKE%20Autopilot.md), [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -380.66, "y": -120.0, "z": 86.91}, {"id": "wiki/entities/index.md", "label": "Entities", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 1, "outDegree": 7, "degree": 8, "pagerank": 0.0188, "isOrphan": false, "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery: Google Cloud's fully managed, serverless data platform for SQL analytics, with partitioned and clustered tables, streaming ingestion, and queryable job metadata. Cloud PubSub: Pub/Sub...", "markdown": "# Entities\n\nOKF v0.3 subdirectory index for `wiki/entities/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery](BigQuery.md): Google Cloud's fully managed, serverless data platform for SQL analytics, with partitioned and clustered tables, streaming ingestion, and queryable job metadata.\n- [Cloud PubSub](Cloud%20PubSub.md): Pub/Sub, Google Cloud's asynchronous messaging service that decouples event producers from consumers through topics and push, pull, or export subscriptions.\n- [Cloud Run](Cloud%20Run.md): Google Cloud's managed platform for running containers as request-driven services and run-to-completion jobs without managing servers or clusters.\n- [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md): Google Cloud's fully managed PostgreSQL service, used in this vault as the transactional store behind an idempotent event consumer.\n- [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md): Google Cloud's managed Kubernetes service, offered in Autopilot and Standard modes, for workloads that need the full Kubernetes API.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 119.98, "y": 40.79, "z": -128.34}, {"id": "wiki/concepts/BigQuery Partition Pruning Check.md", "label": "BigQuery Partition Pruning Check", "baseName": "BigQuery Partition Pruning Check", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "Attested Computation", "status": "stable", "updated": "", "tags": ["gcp/data", "okf/attested-computation", "observability/query-audit"], "aliases": [], "inDegree": 9, "outDegree": 7, "degree": 16, "pagerank": 0.4797, "isOrphan": false, "excerpt": "This Attested Computation turns the design rules in BigQuery Partitioning and Clustering into evidence. For each recent single table query against a partitioned table, it compares the bytes the query processed with the logical size of the table it read. A near...", "markdown": "# BigQuery Partition Pruning Check\n\nThis Attested Computation turns the design rules in [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md) into evidence. For each recent single-table query against a partitioned table, it compares the bytes the query processed with the logical size of the table it read. A `scan_ratio` near 1.0 means the query read about as much data as the table holds, so its partition filter, if it had one, pruned almost nothing.[^bq-jobs-view][^bq-table-storage]\n\n## Parameters\n\n| Name | Type | Meaning |\n| :--- | :--- | :--- |\n| `lookback_days` | integer | Trailing window of finished query jobs to audit, counted back from the time of the run. The JOBS view keeps 180 days of history. |\n\nThe weekly check in the [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) corresponds to `lookback_days = 7`; a longer window turns the same output into a trend line.[^bq-jobs-view]\n\n## Receipt and Attestation\n\n- **Executor**: The SQL in the Computation section runs as a BigQuery query job, and the receipt for the run is that job's `job_id` and `total_bytes_billed`.\n- **Attester**: `INFORMATION_SCHEMA.JOBS` records every job in the project, including its query text, final state, and bytes billed. A consumer checks a receipt by looking up its `job_id` in the view and comparing the recorded values. A receipt that does not match is not attested.[^bq-jobs-view]\n- **Permissions**: Reading every user's jobs requires `bigquery.jobs.listAll`, and reading `TABLE_STORAGE` requires table metadata access through `bigquery.tables.get` and `bigquery.tables.list`.[^bq-jobs-view][^bq-table-storage]\n\n## Reading the Results\n\n- **Ratio Near or Above 1.0**: The query read roughly the whole table. Check its filter on the partitioning column first: a filter whose value comes from a subquery, or that mixes in other columns, does not prune.[^bq-query-partitions]\n- **Low Ratio**: Not proof of pruning. BigQuery also reads only the columns a query references, so a narrow query over every partition can still look small. Confirm with the query plan.\n- **Repeat Offenders**: Group the output by `user_email` or `table_path` to find dashboards and scheduled queries that need a constant date filter, then make the filter mandatory with the [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md).\n- **Out of Scope**: Unpartitioned tables such as the [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) never appear, because there is nothing to prune. Neither do queries that join several tables, since their bytes cannot be attributed to one table.\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md)\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n\n# Computation\n\n`​``sql\n-- Rank recent single-table SELECT jobs on partitioned tables by the share of\n-- each table's logical bytes they processed. Replace region-us with the\n-- region that holds your datasets.\nWITH recent_jobs AS (\n  SELECT\n    job_id,\n    user_email,\n    creation_time,\n    total_bytes_processed,\n    total_bytes_billed,\n    referenced_tables[SAFE_OFFSET(0)] AS ref\n  FROM `region-us`.INFORMATION_SCHEMA.JOBS\n  WHERE creation_time \u003e= TIMESTAMP_SUB(CURRENT_TIMESTAMP(), INTERVAL @lookback_days DAY)\n    AND job_type = 'QUERY'\n    AND statement_type = 'SELECT'\n    AND state = 'DONE'\n    AND error_result IS NULL\n    AND cache_hit IS NOT TRUE\n    AND ARRAY_LENGTH(referenced_tables) = 1\n),\npartitioned_tables AS (\n  SELECT\n    project_id,\n    table_schema,\n    table_name,\n    total_partitions,\n    total_logical_bytes\n  FROM `region-us`.INFORMATION_SCHEMA.TABLE_STORAGE\n  WHERE deleted IS NOT TRUE\n    AND total_partitions \u003e 0\n    AND total_logical_bytes \u003e 0\n)\nSELECT\n  j.job_id,\n  j.user_email,\n  j.creation_time,\n  FORMAT('%s.%s.%s', t.project_id, t.table_schema, t.table_name) AS table_path,\n  t.total_partitions,\n  j.total_bytes_processed,\n  j.total_bytes_billed,\n  t.total_logical_bytes,\n  ROUND(SAFE_DIVIDE(j.total_bytes_processed, t.total_logical_bytes), 3) AS scan_ratio\nFROM recent_jobs AS j\nJOIN partitioned_tables AS t\n  ON t.project_id = j.ref.project_id\n  AND t.table_schema = j.ref.dataset_id\n  AND t.table_name = j.ref.table_id\nORDER BY scan_ratio DESC, j.total_bytes_billed DESC\nLIMIT 50;\n`​``", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 182.12, "y": -240.98, "z": -75.46}, {"id": "wiki/concepts/BigQuery Partitioning and Clustering.md", "label": "BigQuery Partitioning and Clustering", "baseName": "BigQuery Partitioning and Clustering", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "stable", "updated": "", "tags": ["gcp/data", "architecture/analytics", "bigquery/storage-layout"], "aliases": [], "inDegree": 10, "outDegree": 8, "degree": 18, "pagerank": 0.5189, "isOrphan": false, "excerpt": "Partitioning divides a BigQuery table into segments by a time unit column, ingestion time, or an integer range. Clustering sorts the storage blocks inside each segment by the values of up to four columns. Together they let BigQuery skip data that a query canno...", "markdown": "# BigQuery Partitioning and Clustering\n\nPartitioning divides a [BigQuery](../entities/BigQuery.md) table into segments by a time-unit column, ingestion time, or an integer range. Clustering sorts the storage blocks inside each segment by the values of up to four columns. Together they let BigQuery skip data that a query cannot need, which cuts bytes processed and latency for the filtered reads that dominate analytical workloads.[^bq-partitioned-tables][^bq-clustered-tables]\n\nThis note **extends** [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md) into the storage tier: the services and jobs described there write the events, and this layout decides how cheaply those events can be read back. It **corroborates** the [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md), because requiring a partition filter only pays off when tables are partitioned on the column that queries actually filter. It also **supersedes** the [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md), the full-scan layout it replaced.\n\n## Design Invariants\n\n- **Partition on Event Time**: Partition append-heavy event tables on the event `TIMESTAMP` or `DATE` column, usually by day, so date-bounded queries read only the partitions in range.[^bq-partitioned-tables]\n- **Filter with Constant Expressions**: Partitions are pruned only when the filter on the partitioning column is a constant expression. A filter whose value comes from table data, such as a subquery, forces a scan of every partition. Keep other columns out of the partition filter expression as well.[^bq-query-partitions]\n- **Require Partition Filters**: Set `require_partition_filter = TRUE` on large tables so a query without a usable filter on the partitioning column fails instead of scanning the full history.[^bq-create-partitions]\n- **Expire Old Partitions**: Set `partition_expiration_days` so partitions past their retention period are dropped automatically rather than removed with large `DELETE` statements.[^bq-create-partitions]\n- **Order Clustering Columns Deliberately**: Column order sets the sort precedence. A query that filters on the first clustering column, or on the first and second together, benefits most, while a filter on only a later column benefits less.[^bq-clustered-tables]\n- **Treat Estimates as Upper Bounds**: A dry run reflects partition pruning before execution, but block pruning from clustering is known only after the query runs. Measure the real effect with [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md).[^bq-clustered-tables]\n\n## Reference Table Definition\n\nThis is the layout that the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) specifies for `analytics.events`: daily partitions on `event_ts`, clustering by tenant and then event type, a mandatory partition filter, and a 400-day partition expiry.\n\n`​``sql\nCREATE TABLE analytics.events\n(\n  event_id   STRING    NOT NULL,\n  event_ts   TIMESTAMP NOT NULL,\n  tenant_id  STRING    NOT NULL,\n  event_type STRING    NOT NULL,\n  session_id STRING,\n  payload    JSON\n)\nPARTITION BY DATE(event_ts)\nCLUSTER BY tenant_id, event_type\nOPTIONS (\n  require_partition_filter = TRUE,\n  partition_expiration_days = 400\n);\n`​``\n\nA query that filters on `event_ts \u003e= TIMESTAMP('[..]')` and `tenant_id = 'tenant-042'` reads only the partitions from November 1 onward and, within them, mostly the blocks that hold that tenant.\n\n## Choosing Between the Two\n\n| Need | Partitioning | Clustering |\n| :--- | :--- | :--- |\n| Accurate bytes estimate before the query runs | Yes, from a dry run | No, known only after execution |\n| Lifecycle by date, such as expiration or overwriting one day | Yes | No |\n| Filters on high-cardinality columns | Poor fit | Strong fit |\n| Several filter columns at once | One partitioning column | Up to four columns |\n| Small amount of data per partition, roughly under 10 GB | Avoid finer partitions | Preferred |\n\nLarge event tables often combine both: daily partitions on event time for lifecycle and pruning, and clustering on the tenant and event type keys that dashboards filter.[^bq-partitioned-tables]\n\n## Related Notes\n\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) (deprecated predecessor)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 121.95, "y": 27.96, "z": 54.13}, {"id": "wiki/concepts/Cloud Run Serverless Containers.md", "label": "Cloud Run Serverless Containers", "baseName": "Cloud Run Serverless Containers", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "stable", "updated": "", "tags": ["gcp/compute", "architecture/serverless", "architecture/containers"], "aliases": [], "inDegree": 10, "outDegree": 12, "degree": 22, "pagerank": 0.4524, "isOrphan": false, "excerpt": "Cloud Run runs a container image in one of two shapes. A service answers HTTP, gRPC, WebSocket, and event push requests on a managed HTTPS endpoint. A job runs one or more tasks to completion and then exits. Google Cloud provisions the instances, terminates TL...", "markdown": "# Cloud Run Serverless Containers\n\n[Cloud Run](../entities/Cloud%20Run.md) runs a container image in one of two shapes. A **service** answers HTTP, gRPC, WebSocket, and event-push requests on a managed HTTPS endpoint. A **job** runs one or more tasks to completion and then exits. Google Cloud provisions the instances, terminates TLS, and scales capacity, so there are no clusters, node pools, or load balancers to operate.[^run-overview]\n\n## Request Flow\n\n`​``mermaid\nflowchart LR\n  Client[\"Client or webhook\"] --\u003e Endpoint[\"HTTPS endpoint\"]\n  Endpoint --\u003e|\"stable share\"| Stable[\"Revision 12 (stable)\"]\n  Endpoint --\u003e|\"canary share\"| Canary[\"Revision 13 (canary)\"]\n  Stable --\u003e Topic[\"Pub/Sub topic\"]\n  Canary --\u003e Topic\n  Scheduler[\"Cloud Scheduler\"] --\u003e Job[\"Cloud Run job\"]\n  Job --\u003e Warehouse[(\"BigQuery\")]\n`​``\n\n## Key Architectural Properties\n\n- **Container Contract**: A service container listens on the port named in the `PORT` environment variable. Its writable file system lives in memory and disappears with the instance, so durable state belongs in a managed store.[^run-contract]\n- **Request-Driven Autoscaling**: Cloud Run adds instances as request concurrency and CPU utilization climb, and removes them as traffic falls, down to zero unless minimum instances are set. Minimum instances trade idle capacity for fewer cold starts.[^run-autoscaling]\n- **Bounded Fan-Out**: A maximum instance count caps how far a revision scales, which protects downstream systems with fixed connection budgets such as [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).[^run-max-instances]\n- **Concurrency per Instance**: One instance serves many requests at once, up to 1,000. Lower the limit for CPU-heavy or non-thread-safe code and raise it for I/O-bound handlers.[^run-concurrency]\n- **Immutable Revisions**: Every deployment creates a new revision. Traffic can be split across revisions by percentage, sent to a tagged revision for testing, or moved back to a known-good revision in one step, which is the basis of [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).[^run-traffic]\n- **Jobs for Batch Work**: Jobs run parallel tasks to completion, so scheduled exports and backfills can reuse the service's container image and identity model.[^run-jobs]\n- **Keyless Service Identity**: Each service or job runs as an IAM service account, and client libraries fetch short-lived tokens from the metadata server. Give every service its own least-privilege account and keep JSON keys out of the image, as described in [Workload Identity Federation](Workload%20Identity%20Federation.md).[^run-identity]\n\n## When to Use It\n\n- **Good Fit**: Stateless APIs, webhook receivers, push handlers for [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md), and scheduled batch jobs whose state lives in [BigQuery](../entities/BigQuery.md), [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), or another managed store.\n- **Poor Fit**: Workloads that need the Kubernetes API, custom operators, DaemonSets, or StatefulSets with persistent volumes. Run those on [GKE Autopilot](GKE%20Autopilot.md), and settle borderline cases with the [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md).\n- **Downstream Storage**: Rows that services and jobs write should land in tables designed with [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md), so analytical reads stay bounded as history grows.\n\n## Related Notes\n\n- [Cloud Run](../entities/Cloud%20Run.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md)\n- [Workload Identity Federation](Workload%20Identity%20Federation.md)\n- [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md)\n- [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 27.93, "y": -107.57, "z": -18.98}, {"id": "wiki/concepts/Event-Driven PubSub Pipelines.md", "label": "Event-Driven PubSub Pipelines", "baseName": "Event-Driven PubSub Pipelines", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "stable", "updated": "", "tags": ["gcp/messaging", "architecture/event-driven", "reliability/backpressure"], "aliases": [], "inDegree": 14, "outDegree": 10, "degree": 24, "pagerank": 0.6468, "isOrphan": false, "excerpt": "An event driven pipeline puts a Pub/Sub topic between the services that produce events and the services that act on them. Producers publish and move on. Each subscription attached to the topic receives the topic's messages and lets its consumer work at its own...", "markdown": "# Event-Driven PubSub Pipelines\n\nAn event-driven pipeline puts a [Pub/Sub](../entities/Cloud%20PubSub.md) topic between the services that produce events and the services that act on them. Producers publish and move on. Each subscription attached to the topic receives the topic's messages and lets its consumer work at its own pace, so a slow or failing consumer holds back neither ingestion nor the other subscriptions.[^pubsub-overview]\n\n## Pipeline Shape\n\nThe diagram follows the pipeline in the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md): one topic, a push subscription for a stateless loader, and an ordered pull subscription for a stateful sessionizer.\n\n`​``mermaid\nflowchart LR\n  Ingest[\"Ingest API (Cloud Run)\"] --\u003e|\"publish, ordering key = session ID\"| Topic[\"events-raw topic\"]\n  Topic --\u003e PushSub[\"loader-push subscription\"]\n  Topic --\u003e PullSub[\"sessionizer-pull subscription (ordered)\"]\n  PushSub --\u003e|\"HTTPS POST with OIDC token\"| Loader[\"Loader (Cloud Run)\"]\n  PullSub --\u003e|\"streaming pull with flow control\"| Sessionizer[\"Sessionizer (GKE Autopilot)\"]\n  Loader --\u003e Events[(\"BigQuery analytics.events\")]\n  Sessionizer --\u003e Sessions[(\"BigQuery analytics.sessions\")]\n  PushSub -.-\u003e|\"after 5 failed deliveries\"| Dead[\"events-dead-letter topic\"]\n  PullSub -.-\u003e Dead\n`​``\n\n## Pull Versus Push Delivery\n\n| Aspect | Pull subscription | Push subscription |\n| :--- | :--- | :--- |\n| Who starts delivery | The subscriber client requests messages | Pub/Sub sends an HTTPS POST to an endpoint |\n| Flow control | The client caps outstanding messages and bytes | Pub/Sub grows or shrinks a push window based on endpoint success |\n| Acknowledgement | Explicit ack, with deadlines extended by the client library | A successful HTTP response acknowledges the message |\n| Exactly-once delivery | Supported, including StreamingPull | Not supported |\n| Typical consumer | Long-running workers on [GKE Autopilot](GKE%20Autopilot.md) | Request-driven handlers on [Cloud Run](Cloud%20Run%20Serverless%20Containers.md) |\n\n- **Choose Pull** when consumers need high throughput, exactly-once delivery, or tight control over how much work is in flight.[^pubsub-pull][^pubsub-exactly-once]\n- **Choose Push** when the consumer is an HTTPS service that should scale with message volume. Keep the endpoint private and have the subscription attach a Google-signed OpenID Connect token for a dedicated service account that holds only the invoker role.[^pubsub-push][^pubsub-push-auth]\n- **Skip the Consumer** when messages only need to land in [BigQuery](../entities/BigQuery.md): a BigQuery subscription writes messages to an existing table as they arrive, with no subscriber code to run.[^pubsub-bigquery]\n\n## Ordering Keys\n\nMessages that share an ordering key, such as a session or account ID, arrive in publish order when they are published in the same region and the subscription has message ordering enabled. Plan for the trade-offs:[^pubsub-ordering]\n\n- **Throughput per Key**: Publishing on any single ordering key is limited to 1 MBps, so prefer high-cardinality keys over one global key.\n- **Ordering Is per Subscription**: Only subscriptions with ordering enabled preserve order. Other subscriptions on the same topic receive the same messages without that guarantee.\n- **Cascading Redelivery**: Redelivering one message also redelivers every later message for that key, even ones already acknowledged, so ordered consumers must be idempotent.\n- **Head-of-Line Blocking**: Unacknowledged messages for one key can delay delivery for other keys. Keep handlers fast, and note that dead-letter forwarding is best effort when combined with ordering.\n\n## Acknowledgement, Retries, and Dead Letters\n\n- **At-Least-Once by Default**: Every subscription type delivers at least once, with no ordering guarantee unless ordering is enabled. A message that is not acknowledged within its ack deadline (10 seconds by default, up to 600 seconds) is delivered again, so consumers must tolerate duplicates. The [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) pattern makes that safe.[^pubsub-subscriptions][^pubsub-properties]\n- **Retry with Backoff**: A retry policy with exponential backoff spaces out redeliveries after negative acknowledgements or expired deadlines instead of retrying immediately.[^pubsub-properties]\n- **Dead-Letter Topics**: After a configurable number of delivery attempts, from 5 to 100, Pub/Sub forwards the message to a dead-letter topic, where it can be inspected and replayed without blocking the main flow.[^pubsub-dead-letter]\n\n## Backpressure\n\n- **Pull Consumers**: Flow control caps outstanding messages and bytes per client. When a limit is reached, the client library stops requesting messages until work drains, and the backlog waits in the subscription.[^pubsub-flow-control]\n- **Push Consumers**: Pub/Sub sizes concurrent push requests with a slow-start algorithm, widening the push window on success and narrowing it on failure. A run of negative acknowledgements triggers a push backoff that pauses delivery briefly.[^pubsub-push]\n- **Bound the Handler**: Cap the [Cloud Run](../entities/Cloud%20Run.md) handler with a maximum instance count so a surge cannot exhaust connections to [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).[^run-max-instances]\n- **Watch the Backlog**: Alert on the age of the oldest unacknowledged message, not only on message counts, because age shows directly when consumers fall behind.[^pubsub-monitoring]\n\n## Related Notes\n\n- [Cloud PubSub](../entities/Cloud%20PubSub.md)\n- [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 308.57, "y": -166.18, "z": 13.45}, {"id": "wiki/concepts/GKE Autopilot.md", "label": "GKE Autopilot", "baseName": "GKE Autopilot", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "stable", "updated": "", "tags": ["gcp/kubernetes", "architecture/containers", "operations/managed-infrastructure"], "aliases": [], "inDegree": 9, "outDegree": 8, "degree": 17, "pagerank": 0.3678, "isOrphan": false, "excerpt": "GKE Autopilot is a mode of operation for Google Kubernetes Engine in which Google Cloud runs the nodes. It sizes capacity from the resource requests in your Pod specifications and manages node configuration, autoscaling, upgrades, and security constraints. Tea...", "markdown": "# GKE Autopilot\n\nGKE Autopilot is a mode of operation for [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) in which Google Cloud runs the nodes. It sizes capacity from the resource requests in your Pod specifications and manages node configuration, autoscaling, upgrades, and security constraints. Teams keep the full Kubernetes API but own workloads rather than virtual machines.[^autopilot-overview][^autopilot-comparison]\n\n## Operating Model\n\n- **Pod-Centric Capacity**: Autopilot configures nodes from the requests your containers declare. It assigns default requests to containers that omit them and enforces minimum and maximum values that depend on the compute class or hardware a Pod asks for, so explicit requests keep scheduling predictable.[^autopilot-requests]\n- **Hardened by Default**: Autopilot blocks privileged containers (apart from verified partner tooling) and SSH access to nodes, and enables Workload Identity Federation for GKE so Pods cannot read sensitive node metadata. Pods reach Google Cloud APIs with short-lived tokens instead of exported keys, as covered in [Workload Identity Federation](Workload%20Identity%20Federation.md).[^autopilot-security]\n- **Managed Upgrades**: Every Autopilot cluster is enrolled in a release channel, Regular by default, and Google Cloud upgrades the control plane and nodes within the maintenance windows and exclusions you set.[^autopilot-overview][^gke-release-channels]\n- **Regional and Shielded**: Autopilot clusters are regional, with Shielded GKE Nodes and Secure Boot preconfigured.[^autopilot-comparison]\n\n## Compute Selection Guide\n\n| Criterion | [Cloud Run](Cloud%20Run%20Serverless%20Containers.md) | GKE Autopilot |\n| :--- | :--- | :--- |\n| Unit of deployment | Service revision or job | Pod, Deployment, StatefulSet, or Job |\n| API surface | Cloud Run Admin API and service YAML | Full Kubernetes API, CRDs, and operators |\n| Scaling signal | Request concurrency and CPU, down to zero | Pod autoscalers, with nodes provisioned from Pod requests |\n| State | External stores only | StatefulSets with persistent volumes |\n| Networking controls | Ingress settings, IAM invoker checks, VPC egress | Services, Gateway API, and network policies |\n| Workload identity | Service account attached to the service | Kubernetes ServiceAccount through Workload Identity Federation for GKE |\n| Best fit | Stateless APIs, push handlers, batch jobs | Long-running services, sidecar-heavy Pods, Kubernetes-native tooling |\n\nThe [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) turns these criteria into a decision path. Many platforms run both. In the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md), the ingest API and loader run on [Cloud Run](../entities/Cloud%20Run.md), while the sessionizer runs on Autopilot because it holds open sessions in memory, keeps a long-lived streaming pull connection, and scales on subscription backlog rather than request rate.\n\n## Related Notes\n\n- [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md)\n- [Workload Identity Federation](Workload%20Identity%20Federation.md)\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 130.19, "y": -222.06, "z": -117.6}, {"id": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "label": "Legacy Unpartitioned Daily Batch Table", "baseName": "Legacy Unpartitioned Daily Batch Table", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "deprecated", "updated": "", "tags": ["gcp/data", "lifecycle/deprecated", "anti-pattern/full-table-scan"], "aliases": [], "inDegree": 8, "outDegree": 5, "degree": 13, "pagerank": 0.4053, "isOrphan": false, "excerpt": "[!WARNING] Deprecated This layout is superseded by BigQuery Partitioning and Clustering. The note stays in the vault so that older runbooks and queries that mention it still resolve, and so that the migration path below is easy to find. In this layout, a night...", "markdown": "# Legacy Unpartitioned Daily Batch Table\n\n\u003e [!WARNING] Deprecated\n\u003e This layout is superseded by [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md). The note stays in the vault so that older runbooks and queries that mention it still resolve, and so that the migration path below is easy to find.\n\nIn this layout, a nightly batch job loads the previous day's export into a single unpartitioned [BigQuery](../entities/BigQuery.md) table, appending each day's rows and occasionally reloading the whole table. A common variant writes one table per day, such as `events_20261117`, and queries them with wildcard tables. Both work while data is small. Neither scales.\n\nThe [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records a concrete case: `analytics.events_daily_batch`, three years of nightly appends that every query read in full, retired in favor of the day-partitioned `analytics.events` table fed by streaming.\n\n## Why It Was Retired\n\n- **Every Query Scans Everything**: Without a partitioning column there is nothing to prune, so a query for yesterday's events reads the full history and bytes processed grow with every nightly load.[^bq-partitioned-tables]\n- **No Partition Filter Enforcement**: `require_partition_filter` applies only to partitioned tables, so nothing stops a dashboard from running full scans. The [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) treats this layout as a violation.[^bq-create-partitions]\n- **Retention Means Rewrites**: Removing old data takes `DELETE` statements over the whole table instead of letting partitions expire on their own.\n- **Reloads Are Not Idempotent**: Rerunning a failed night appends the same rows a second time unless the job deletes them first, because there is no single partition to overwrite.\n- **Date-Sharded Variant**: Per-day tables make BigQuery keep a separate schema and metadata for each shard, and may require a permission check on every table a query touches, which adds query overhead. Partitioned tables perform better.[^bq-partitioned-tables]\n\n## Migration Path\n\n1. **Backfill the Replacement**: Copy history into a partitioned and clustered table with `INSERT ... SELECT` from the legacy table, or create one with `CREATE TABLE ... PARTITION BY ... CLUSTER BY ... AS SELECT`, following [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md). Set `require_partition_filter` and a partition expiration from day one.[^bq-create-partitions]\n2. **Convert Shards**: For the date-sharded variant, the `bq partition` command converts a set of shards into a single ingestion-time partitioned table.[^bq-create-partitions]\n3. **Keep Readers Working**: Repoint dashboards to a compatibility view, such as `analytics.events_daily_batch_v`, that selects from the new table. Queries through the view must now carry a date filter.\n4. **Run Side by Side**: Keep both tables for a validation window, compare daily row counts, and confirm pruning with [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md).\n5. **Retire the Batch Load**: Stop the nightly load, then delete the legacy table. If a batch feed has to stay, point it at the day's partition with a partition decorator and load with `--replace=true`, so a rerun overwrites that one day instead of duplicating it.[^bq-load-partitions]\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md) (replacement)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md)\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 371.08, "y": -100.87, "z": -33.34}, {"id": "wiki/concepts/Workload Identity Federation.md", "label": "Workload Identity Federation", "baseName": "Workload Identity Federation", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "stable", "updated": "", "tags": ["gcp/security", "security/identity", "security/keyless"], "aliases": [], "inDegree": 14, "outDegree": 7, "degree": 21, "pagerank": 0.6361, "isOrphan": false, "excerpt": "A service account key is a long lived bearer credential: anyone who copies the JSON file can act as that service account until someone notices and revokes the key. Keyless authentication removes the file. Each workload proves who it is with a credential its pl...", "markdown": "# Workload Identity Federation\n\nA service account key is a long-lived bearer credential: anyone who copies the JSON file can act as that service account until someone notices and revokes the key. Keyless authentication removes the file. Each workload proves who it is with a credential its platform already issues, and Google Cloud trades that credential for a short-lived access token.[^iam-key-practices]\n\n- **On Google Cloud Runtimes**: [Cloud Run](../entities/Cloud%20Run.md) and similar platforms do this for you. The workload runs as an attached service account, and the metadata server issues its tokens.[^run-identity]\n- **Everywhere Else**: For [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) Pods and workloads outside Google Cloud, Workload Identity Federation does the trade. The workload presents a Kubernetes ServiceAccount token, an OIDC token, or a SAML assertion to the Security Token Service, which verifies it and returns a federated token under the OAuth 2.0 token exchange specification.[^iam-wif]\n\n## How the Exchange Works\n\n`​``mermaid\nflowchart LR\n  subgraph Workloads[\"Workloads\"]\n    Run[\"Cloud Run service\"]\n    Pod[\"GKE Pod\"]\n    Ext[\"CI or on-premises job\"]\n  end\n  Run --\u003e|\"metadata server\"| Token[\"Short-lived access token\"]\n  Pod --\u003e|\"GKE metadata server and STS\"| Token\n  Ext --\u003e|\"OIDC or SAML token to STS\"| Token\n  Token --\u003e APIs[\"Google Cloud APIs\"]\n  Token --\u003e SQL[\"Cloud SQL IAM database login\"]\n`​``\n\n1. **Trust**: A workload identity pool trusts an identity provider. Attribute mappings translate claims in the provider's tokens into Google Cloud attributes, and an attribute condition, written in CEL, rejects any credential whose attributes do not match.[^iam-wif]\n2. **Exchange**: The workload sends its token to the Security Token Service and receives a short-lived federated token in return.[^iam-wif]\n3. **Authorize**: IAM roles are granted to the federated principal directly, or the principal is allowed to impersonate a service account. Neither path involves an exported key.[^iam-wif]\n\n## Keyless Paths by Runtime\n\n| Runtime | Keyless mechanism | Identity that IAM sees |\n| :--- | :--- | :--- |\n| [Cloud Run](../entities/Cloud%20Run.md) service or job | Attached service account, tokens from the metadata server | The attached service account |\n| [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) Pod | Workload Identity Federation for GKE, enabled by default on [GKE Autopilot](GKE%20Autopilot.md) | A principal for the Kubernetes ServiceAccount, or a service account it impersonates |\n| CI/CD or on-premises job | Workload identity pool with an OIDC or SAML 2.0 provider | A federated principal built from mapped token attributes |\n| [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) login | Automatic IAM database authentication through the Cloud SQL Auth Proxy or a language connector | An IAM database user named after the service account |\n\n- **Cloud Run**: Give each service and job its own user-managed service account instead of the Compute Engine default account, and never point `GOOGLE_APPLICATION_CREDENTIALS` at a key file. Client libraries request tokens from the instance metadata server automatically.[^run-identity]\n- **GKE**: Enabling the feature creates a fixed workload identity pool named `PROJECT_ID.svc.id.goog`. Grant roles to principals such as `principal://iam.googleapis.com/projects/PROJECT_NUMBER/locations/global/workloadIdentityPools/PROJECT_ID.svc.id.goog/subject/ns/NAMESPACE/sa/KSA_NAME`. The GKE metadata server on every node intercepts credential requests from Pods and obtains tokens for the Pod's Kubernetes ServiceAccount rather than the node's service account.[^gke-wif]\n- **Deployment Pipelines**: Federate the CI/CD system's OIDC tokens and pin attribute conditions to the exact repository and branch, so the pipeline needs no long-lived deploy key.[^iam-wif-pipelines]\n- **Cloud SQL for PostgreSQL**: With automatic IAM database authentication, the connector requests and refreshes one-hour OAuth 2.0 access tokens and presents them in place of a password. A service account's database user is its email without the `.gserviceaccount.com` suffix, for example `events-loader@my-project.iam`.[^sql-iam-auth]\n\n## SPIFFE Identities for Workload-to-Workload mTLS\n\nFederation covers calls to Google Cloud APIs. For calls between workloads, managed workload identities, which are built on SPIFFE and in Preview for GKE at the time of writing, provision X.509 credentials and trust anchors from Certificate Authority Service so services can authenticate each other over mutual TLS. A GKE workload's SPIFFE ID uses the same pool as its trust domain, in the form `spiffe://PROJECT_ID.svc.id.goog/ns/NAMESPACE/sa/KSA_NAME`. The identity a Pod presents to Google Cloud APIs and the identity it presents to its peers therefore stay aligned, and neither depends on a shared secret.[^managed-wi]\n\n## Guardrails\n\n- **Block Key Creation**: Enforce the `iam.managed.disableServiceAccountKeyCreation` organization policy constraint so new keys cannot be created, then find and delete the keys that already exist.[^org-policy-keys][^iam-key-practices]\n- **Constrain Federation**: Write attribute conditions that pin the exact repository, branch, or workload, so a token from an unrelated user of the same identity provider cannot be exchanged.[^iam-wif]\n- **One Identity per Workload**: Give each application its own single-purpose service account so audit logs stay attributable and a compromised workload cannot borrow another workload's permissions.[^iam-sa-practices]\n\n## Related Notes\n\n- [Cloud Run](../entities/Cloud%20Run.md)\n- [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md)\n- [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 200.69, "y": 89.32, "z": -110.41}, {"id": "wiki/concepts/index.md", "label": "Core Concepts", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 1, "outDegree": 9, "degree": 10, "pagerank": 0.0188, "isOrphan": false, "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery Partition Pruning Check: Attested BigQuery SQL computation that ranks recent single table queries on partitioned tables by the share of the table they scanned, exposing partition filte...", "markdown": "# Core Concepts\n\nOKF v0.3 subdirectory index for `wiki/concepts/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md): Attested BigQuery SQL computation that ranks recent single-table queries on partitioned tables by the share of the table they scanned, exposing partition filters that fail to prune.\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md): Table layout techniques in BigQuery that divide data by a partitioning column and sort storage blocks by clustering columns, so filtered queries read less data and finish faster.\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md): Request-driven container platform that runs stateless services and run-to-completion jobs on Google Cloud, scaling from zero without cluster operations.\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md): Design principles for decoupling producers and consumers with Pub/Sub topics and subscriptions, covering pull and push delivery, ordering keys, acknowledgement, dead-lettering, and backpressure.\n- [GKE Autopilot](GKE%20Autopilot.md): Mode of Google Kubernetes Engine in which Google Cloud provisions, scales, upgrades, and hardens the nodes, so teams operate Kubernetes workloads rather than virtual machines.\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md): Deprecated BigQuery layout in which a nightly batch job appends each day's export to one unpartitioned table, forcing full-table scans; superseded by partitioned and clustered tables.\n- [Workload Identity Federation](Workload%20Identity%20Federation.md): Keyless authentication in which workloads trade platform-issued OIDC, SAML, or Kubernetes credentials for short-lived Google Cloud tokens instead of storing service account JSON keys.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 66.49, "y": 152.81, "z": 72.93}, {"id": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "label": "Cloud Run vs GKE Autopilot Decision Matrix", "baseName": "Cloud Run vs GKE Autopilot Decision Matrix", "group": "synthesis", "color": "#00ACC1", "badge": "Synthesis", "type": "synthesis", "status": "stable", "updated": "", "tags": ["gcp/compute", "synthesis/decision-matrix", "architecture/containers"], "aliases": [], "inDegree": 11, "outDegree": 15, "degree": 26, "pagerank": 0.419, "isOrphan": false, "excerpt": "Cloud Run and Google Kubernetes Engine in Autopilot mode both run the same container image without node management by the team. The decision is how much of the Kubernetes API the workload needs. Cloud Run is best suited to stateless, request driven and event d...", "markdown": "# Cloud Run vs GKE Autopilot Decision Matrix\n\n[Cloud Run](../entities/Cloud%20Run.md) and [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) in Autopilot mode both run the same container image without node management by the team. The decision is how much of the Kubernetes API the workload needs. Cloud Run is best suited to stateless, request-driven and event-driven services, while GKE is best suited to stateful applications, complex microservices, and cases where deep control over Kubernetes is essential.[^gke-and-cloud-run]\n\n## Decision Table\n\n| Criterion | Lean toward [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) | Lean toward [Autopilot](../concepts/GKE%20Autopilot.md) | Related note |\n| :--- | :--- | :--- | :--- |\n| Infrastructure to operate | No cluster to create or manage[^run-overview] | Google manages nodes, while the team stays responsible for the core Kubernetes aspects[^gke-autopilot-overview][^gke-and-cloud-run] | [Autopilot concept](../concepts/GKE%20Autopilot.md) |\n| Workload shape | Stateless services, functions, and jobs that run to completion[^gke-and-cloud-run] | Stateful applications and complex microservices with specific resource needs[^gke-and-cloud-run] | [Reference architecture](Google%20Cloud%20Serverless%20Analytics%20Reference.md) |\n| Kubernetes API | Not needed by the workload | Operators, custom resources, or existing manifests are part of the design | [GKE](../entities/Google%20Kubernetes%20Engine.md) |\n| Scaling | Request-driven, down to zero instances when idle[^run-autoscaling] | Replica counts follow CPU, memory, or custom metrics | [Serverless containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) |\n| Request shape | HTTP, gRPC, or WebSocket requests that finish within the timeout, 5 minutes by default and 60 at most[^run-overview][^run-request-timeout] | Custom TCP or UDP protocols, or work that outlives a request timeout | [Cloud Run](../entities/Cloud%20Run.md) |\n| Event consumption | Push delivery to a service, or a worker pool for always-on pull consumers[^run-overview] | Consumers that also need Kubernetes scheduling, storage, or operators | [Pub/Sub pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) |\n| State | State is kept in [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](../entities/BigQuery.md) | Pods need stable identities or a persistent volume for each replica | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| Rollouts | Built-in revision traffic splitting[^run-rollouts] | Rolling updates, with canaries added through a gateway or delivery pipeline | [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Identity | A service account attached to each service[^run-service-identity] | Kubernetes ServiceAccounts referenced directly in IAM policies[^gke-workload-identity] | [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| Tracing | Not a differentiator: OpenTelemetry spans are exported the same way | Not a differentiator: OpenTelemetry spans are exported the same way | [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n\n## Illustrative Workload Mix\n\nThe chart below is a planning example for a platform team that sorts its container workloads by class. The percentages are illustrative, not measured data. Replace them with your own inventory before using the chart in a review.\n\n`​``mermaid\npie title Illustrative workload mix by class\n  \"Stateless HTTP APIs\" : 40\n  \"Event-driven consumers\" : 20\n  \"Scheduled and batch jobs\" : 15\n  \"Stateful services\" : 15\n  \"Operators and custom agents\" : 10\n`​``\n\n| Workload class | Usual home | Reason |\n| :--- | :--- | :--- |\n| Stateless HTTP APIs | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) service | Request-driven scaling and revision traffic splitting cover the need |\n| Event-driven consumers | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) service or worker pool | Push and pull consumers of [Pub/Sub](../entities/Cloud%20PubSub.md) run without a cluster |\n| Scheduled and batch jobs | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) job | The task runs to completion and then releases its instances |\n| Stateful services | [Autopilot](../concepts/GKE%20Autopilot.md) | Stable pod identity and persistent volumes are Kubernetes features |\n| Operators and custom agents | [Autopilot](../concepts/GKE%20Autopilot.md) | Custom resources and controllers require the Kubernetes API |\n\nIn this example, the first three classes, 75 percent of workloads, lean toward Cloud Run and the remaining 25 percent lean toward Autopilot.\n\n## Applied to the Design Brief\n\n[Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) places three components with the same criteria:\n\n| Component | Runtime | Deciding factors |\n| :--- | :--- | :--- |\n| Ingest API | [Cloud Run](../entities/Cloud%20Run.md) | Stateless, request-driven, and bursty, with scaling to zero overnight |\n| Loader | [Cloud Run](../entities/Cloud%20Run.md) | Stateless, one push request for each message from [Pub/Sub](../entities/Cloud%20PubSub.md) |\n| Sessionizer | [GKE](../entities/Google%20Kubernetes%20Engine.md) in [Autopilot](../concepts/GKE%20Autopilot.md) mode | In-memory session state, a long-lived streaming pull connection, and scaling on backlog |\n\nThe brief leaves one question open: Cloud Run worker pools, which handle always-on pull workloads, were not evaluated for the sessionizer.[^run-overview] If they meet its state and scaling needs, that placement should be revisited.\n\n## Decision Rules\n\n- **Start with the simpler runtime**: Place a new stateless workload on Cloud Run and move it only when it needs something Cloud Run does not offer for that workload shape. The same image runs on both platforms, and the Cloud Run Admin API v1 is designed to be compatible with the Kubernetes API, which keeps a later move small.[^gke-and-cloud-run]\n- **Treat Kubernetes features as hard requirements**: Custom resources, operators, per-replica persistent volumes, and non-HTTP protocols point to Autopilot regardless of team preference.\n- **Use both when the system has both shapes**: Running some workloads on each platform is a supported strategy.[^gke-and-cloud-run] [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md) does exactly that, with ingestion on Cloud Run and stateful processing on Autopilot.\n- **Keep the cross-cutting controls identical**: Identity, tracing, and idempotent event handling should not depend on the runtime. [Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md) applies to both.\n- **Revisit when the shape changes**: A Cloud Run service that has grown always-on instances and several sidecars, or a Deployment that is one stateless container scaled by request load, is a sign the workload sits on the wrong side of the table.\n\n## Related Notes\n\n- [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) and [GKE Autopilot](../concepts/GKE%20Autopilot.md) describe each runtime on its own terms.\n- [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) details the Cloud Run rollout model referenced in the table.\n- [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) covers keyless identity for both runtimes.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -292.35, "y": 322.85, "z": -170.33}, {"id": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "label": "Google Cloud Serverless Analytics Reference", "baseName": "Google Cloud Serverless Analytics Reference", "group": "synthesis", "color": "#00ACC1", "badge": "Synthesis", "type": "synthesis", "status": "stable", "updated": "", "tags": ["gcp/architecture", "synthesis/serverless", "architecture/event-driven"], "aliases": [], "inDegree": 18, "outDegree": 20, "degree": 38, "pagerank": 0.8878, "isOrphan": false, "excerpt": "This synthesis connects stateless ingestion on Cloud Run, asynchronous delivery through Pub/Sub, stateful processing on Google Kubernetes Engine, a deduplication ledger in Cloud SQL for PostgreSQL, and partitioned analytics in BigQuery into one composable refe...", "markdown": "# Google Cloud Serverless Analytics Reference\n\nThis synthesis connects stateless ingestion on [Cloud Run](../entities/Cloud%20Run.md), asynchronous delivery through [Pub/Sub](../entities/Cloud%20PubSub.md), stateful processing on [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md), a deduplication ledger in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), and partitioned analytics in [BigQuery](../entities/BigQuery.md) into one composable reference pattern.[^gcp-arch-center] It generalizes the platform described in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) and the table rules in [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md).\n\n## End-to-End Sequence\n\n`​``mermaid\nsequenceDiagram\n  autonumber\n  participant Client as Client\n  participant Ingest as Cloud Run ingest API\n  participant Topic as Pub/Sub topic\n  participant Loader as Cloud Run loader\n  participant SQL as Cloud SQL ledger\n  participant BQ as BigQuery\n  participant GKE as GKE sessionizer\n  Client-\u003e\u003eIngest: POST /events with traceparent\n  Ingest-\u003e\u003eTopic: Publish with event_id\n  Ingest--\u003e\u003eClient: Success after publish is acknowledged\n  Topic-\u003e\u003eLoader: Push delivery\n  Loader-\u003e\u003eSQL: Look up event_id\n  Loader-\u003e\u003eBQ: Append row to analytics.events\n  Loader-\u003e\u003eSQL: Insert event_id\n  Loader--\u003e\u003eTopic: Success response acknowledges\n  Topic-\u003e\u003eGKE: Streaming pull with ordering keys\n  GKE-\u003e\u003eBQ: Write closed sessions\n  Note over Topic,Loader: Five failed deliveries go to a dead-letter topic\n`​``\n\n## Component Roles\n\n| Layer | Service | Role in the flow | Governing notes |\n| :--- | :--- | :--- | :--- |\n| Ingestion edge | [Cloud Run](../entities/Cloud%20Run.md) | Validates each event, publishes it, and reports success only after the publish is acknowledged | [Serverless containers](../concepts/Cloud%20Run%20Serverless%20Containers.md), [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Event backbone | [Pub/Sub](../entities/Cloud%20PubSub.md) | Buffers events and delivers them at least once to a push and a pull subscription[^pubsub-subscriptions] | [Pub/Sub pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md), [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| Stateless loading | [Cloud Run](../entities/Cloud%20Run.md) | Turns each pushed message into one appended row | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n| Stateful processing | [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) | Holds open sessions in memory and scales on backlog, on Autopilot | [GKE Autopilot](../concepts/GKE%20Autopilot.md), [Decision matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) |\n| Deduplication ledger | [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Records each processed `event_id` under a primary key | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| Analytics | [BigQuery](../entities/BigQuery.md) | Stores events in a table partitioned by day and clustered by tenant and event type[^bq-partitioned-tables] | [Partitioning and clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [Filter guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) |\n\n## Design Decisions\n\n- **Success means published**: The ingestion service validates, publishes, and only then answers the client. Slow or failing downstream work never holds a client connection open, and an accepted event no longer depends on the ingest instance.\n- **One topic, two delivery modes**: A push subscription drives the stateless loader, and a pull subscription with ordering keys feeds the stateful consumer. [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) explains the choice.\n- **Each workload on the runtime that fits it**: Stateless, request-driven services suit Cloud Run. Stateful applications and workloads that need deep control over Kubernetes suit GKE.[^gke-and-cloud-run] [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) gives the criteria.\n- **Idempotency instead of exactly-once**: Delivery is at least once, so the loader follows [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) and the events table keeps `event_id` for read-time deduplication.\n- **No stored credentials**: Cloud Run services use their attached identity, GKE pods use Workload Identity Federation for GKE, and the loader signs in to PostgreSQL with IAM database authentication. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Partitioned by default**: Event tables follow [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), and [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) rejects queries that cannot prune. This replaces the layout recorded in [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md).\n- **One trace per event**: The `traceparent` context travels in message attributes from the HTTP request to the warehouse write, following [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Alternative Considered\n\nA BigQuery subscription can write messages straight to a table with no consumer code.[^pubsub-bigquery-subscriptions] The design brief set it aside because its loader also validates and reshapes payloads. It remains the simpler choice when messages can land unchanged.\n\n## Architectural Composition\n\n- **Stateless edge and ingestion**: Deploy bursty HTTP APIs and webhook receivers on [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) so capacity follows demand, and release them with [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Asynchronous backbone**: Use the delivery modes in [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) to separate ingestion from processing and to absorb bursts.\n- **Stateful and operator-driven services**: Run long-lived Kubernetes workloads, custom controllers, and multi-container pods on [GKE Autopilot](../concepts/GKE%20Autopilot.md).\n- **Analytical storage layout**: Land telemetry in tables configured with [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) and validate scan efficiency with [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md).\n\n## Operating the Reference\n\n[Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md) turns the decisions above into launch gates: keyless identity, an end-to-end trace, a tested rollback, duplicate-safe consumers, and bounded analytical scans.\n\n## Source Context\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) supplies the components, targets, and runtime decisions.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) supplies the table layout, scan, and access rules.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -82.99, "y": 56.5, "z": -180.5}, {"id": "wiki/synthesis/Production Readiness and Observability Checklist.md", "label": "Production Readiness and Observability Checklist", "baseName": "Production Readiness and Observability Checklist", "group": "synthesis", "color": "#00ACC1", "badge": "Synthesis", "type": "synthesis", "status": "stable", "updated": "", "tags": ["gcp/operations", "synthesis/production-readiness", "architecture/observability"], "aliases": [], "inDegree": 18, "outDegree": 15, "degree": 33, "pagerank": 0.9449, "isOrphan": false, "excerpt": "This checklist is the launch gate for Google Cloud Serverless Analytics Reference. It unites five controls that are each defined in their own note, and asks for one piece of verifiable evidence per control. The selection follows the operational excellence and ...", "markdown": "# Production Readiness and Observability Checklist\n\nThis checklist is the launch gate for [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md). It unites five controls that are each defined in their own note, and asks for one piece of verifiable evidence per control. The selection follows the operational excellence and reliability pillars of the Well-Architected Framework: define objectives, monitor comprehensively, manage change, and recover automatically.[^waf-operational-excellence][^waf-reliability]\n\n## Gate Order\n\n`​``mermaid\nflowchart LR\n  Identity[Keyless identity] --\u003e Trace[End-to-end trace]\n  Trace --\u003e Rollout[Safe rollout]\n  Rollout --\u003e Consumer[Duplicate-safe consumers]\n  Consumer --\u003e Scans[Bounded analytical scans]\n  Scans --\u003e Launch([Production launch])\n`​``\n\nThe order is deliberate. Telemetry export and database access depend on identity, the rollout gate needs traces as evidence, and the consumer and scan gates are verified by replaying traffic through a release that can be rolled back.\n\n## Launch Gates\n\n| Gate | Control | Pass criteria | Evidence | Owning note |\n| :--- | :--- | :--- | :--- | :--- |\n| 1 | Keyless identity | No user-managed service account keys exist. Workloads use attached or federated identities, and database logins use IAM authentication.[^iam-wif][^sql-iam-auth] | Empty key inventory and reviewed IAM bindings | [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| 2 | End-to-end trace | One synthetic event produces a single trace in Cloud Trace that covers the HTTP request, the publish, the consumer, and the SQL statement.[^cloud-trace-docs] | Link to the trace | [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n| 3 | Safe rollout | New revisions start with no traffic and pass a canary gate with a fixed hold at each step, and the rollback command has been exercised. | Record of the last rollback drill | [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| 4 | Duplicate-safe consumers | Delivering the same event twice produces one durable effect. The dead-letter topic has a subscription and an alert.[^pubsub-monitoring] | Replay test result and alert policy | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| 5 | Bounded analytical scans | Event tables require a partition filter, scheduled queries set a scan limit, and recent job history shows no unexpected full scans.[^bq-jobs-view] | Output of the attested computation | [Pruning check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) |\n\n## Signals to Alert On\n\n| Signal | Source | What it protects |\n| :--- | :--- | :--- |\n| Error budget consumption | Service-level objective on the [Cloud Run](../entities/Cloud%20Run.md) service[^slo-monitoring] | Stops a rollout before users notice |\n| Oldest unacknowledged message age | Regional backlog metric on the [Pub/Sub](../entities/Cloud%20PubSub.md) subscription[^pubsub-monitoring] | Shows a consumer that is falling behind |\n| Dead-letter message count | Forwarding metric on the same subscription[^pubsub-monitoring] | Surfaces poison messages |\n| Connection saturation | Database metrics for [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Catches a consumer or canary that exhausts connections |\n| Bytes processed per query | Job history in [BigQuery](../entities/BigQuery.md)[^bq-jobs-view] | Detects pruning regressions on event tables |\n\n## What the Controls Share\n\n- **Identity comes first**: Trace exporters, publishers, and database clients all authenticate as the workload. When identity is misconfigured the first symptom is often missing telemetry, which looks like an observability fault. Closing [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) first removes that ambiguity.\n- **Idempotency makes rollback safe**: A rollback replays work that was in flight. Without the deduplication keys from [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) would trade one incident for another.\n- **Tracing is the evidence for the other gates**: The revision attribute shows which revision handled a request, repeated process spans show retries, and the SQL comment ties a slow statement to its request. [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) is therefore a dependency of the rollout and consumer gates, not an optional extra.\n- **Prevention and measurement are different controls**: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) blocks unfiltered queries at query time, while [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures what queries actually scanned. The gate asks for both because a required filter can still be too wide.\n\n## Review Cadence\n\n- **Before the first launch**: Pass all five gates and record the evidence.\n- **Every release**: Run gates 2 and 3 in the delivery pipeline.\n- **Weekly**: Run [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) over the last 7 days of jobs, as the governance notes require, and review the dead-letter subscription.\n- **After an incident**: Add the signal that would have caught it, then update this note.\n\n## Source Context\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) states the targets behind gates 1 to 4: no exported keys, one trace for each event, a staged rollout, and duplicates removable by `event_id`.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) states the rules behind gate 5 and leaves open whether the pruning check should block a deployment or only report.\n\n## Related Notes\n\n- [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md) is the architecture these gates protect.\n- [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) explains why the gates do not depend on the runtime.\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery behavior behind gate 4.\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) is the preventive half of gate 5.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -353.39, "y": 252.92, "z": -53.86}, {"id": "wiki/synthesis/index.md", "label": "Synthesis", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 1, "outDegree": 5, "degree": 6, "pagerank": 0.0188, "isOrphan": false, "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). Cloud Run vs GKE Autopilot Decision Matrix: Criteria for placing a containerized workload on Cloud Run or GKE Autopilot, with a decision table and an illustrative workload mix. Google Cloud Ser...", "markdown": "# Synthesis\n\nOKF v0.3 subdirectory index for `wiki/synthesis/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md): Criteria for placing a containerized workload on Cloud Run or GKE Autopilot, with a decision table and an illustrative workload mix.\n- [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md): Reference architecture combining Cloud Run ingestion and loading, Pub/Sub delivery, a stateful GKE Autopilot consumer, a Cloud SQL for PostgreSQL deduplication ledger, and partitioned BigQuery analytics.\n- [Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md): Five launch gates for the serverless analytics reference: keyless identity, end-to-end tracing, safe rollout, duplicate-safe consumers, and bounded analytical scans.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 71.96, "y": 202.81, "z": -70.39}, {"id": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "label": "Idempotent Event Consumer and Dead-Letter Queue", "baseName": "Idempotent Event Consumer and Dead-Letter Queue", "group": "pattern", "color": "#FBBC04", "badge": "Pattern", "type": "pattern", "status": "stable", "updated": "", "tags": ["gcp/messaging", "pattern/reliability", "architecture/event-driven"], "aliases": [], "inDegree": 14, "outDegree": 10, "degree": 24, "pagerank": 0.6821, "isOrphan": false, "excerpt": "An idempotent consumer records a deduplication key together with the effect of a message, so a redelivered message changes nothing. A dead letter topic takes messages that keep failing out of the main subscription, so one bad payload cannot stall the backlog. ...", "markdown": "# Idempotent Event Consumer and Dead-Letter Queue\n\nAn **idempotent consumer** records a deduplication key together with the effect of a message, so a redelivered message changes nothing. A **dead-letter topic** takes messages that keep failing out of the main subscription, so one bad payload cannot stall the backlog. Together they make at-least-once delivery from [Pub/Sub](../entities/Cloud%20PubSub.md) safe to land in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](../entities/BigQuery.md).\n\n## Problem\n\n- **Redelivery is normal**: Pub/Sub offers at-least-once delivery by default. A message is redelivered when it is not acknowledged before its deadline, and in rare cases even after an acknowledgment succeeded.[^pubsub-subscriptions]\n- **Exactly-once delivery has a narrow scope**: It is available only on pull subscriptions and only within a single region. Push and export subscriptions do not support it, and a publisher that retries can still create several messages with different message IDs for one logical event.[^pubsub-exactly-once]\n- **Poison messages block healthy ones**: A message that can never be processed is retried until it expires, which consumes consumer capacity and hides the real backlog.[^pubsub-dead-letter]\n\n## Solution\n\n`​``mermaid\nflowchart TD\n  Topic[Events topic] --\u003e Sub[Subscription with retry policy]\n  Sub --\u003e Consumer[Idempotent consumer]\n  Sub -.-\u003e|Delivery attempts exhausted| DLT[Dead-letter topic]\n  Consumer --\u003e Check{Event ID already recorded?}\n  Check --\u003e|No| Write[Apply effect and record event ID]\n  Check --\u003e|Yes| Skip[Skip the effect]\n  Write --\u003e Ack[Acknowledge]\n  Skip --\u003e Ack\n  DLT --\u003e Triage[Triage subscription and replay tool]\n`​``\n\nThree rules hold the pattern together:\n\n- **Key on the event, not the delivery**: The producer assigns an `event_id` once, before the first publish attempt, and sends it with the message. The Pub/Sub message ID is not a safe key, because publisher retries can produce more than one ID for the same event.[^pubsub-exactly-once]\n- **Make it durable, then acknowledge**: The consumer acknowledges only after both the effect and the key are stored. A crash before the acknowledgment causes a redelivery, which the key check absorbs.\n- **Bound the retries**: The subscription uses exponential backoff and forwards a message to a dead-letter topic after a fixed number of delivery attempts.[^pubsub-retry-policy][^pubsub-dead-letter]\n\n## Sink Recipes\n\n| Sink | Deduplication mechanism | Remaining gap |\n| :--- | :--- | :--- |\n| [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), effect and key in one database | A unique constraint on `event_id`, written in the same transaction as the business change with `INSERT ... ON CONFLICT DO NOTHING` | None. The transaction commits both or neither. |\n| [BigQuery](../entities/BigQuery.md) append guarded by a [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) ledger | Look up `event_id` in the ledger, append the row, insert the key, then acknowledge | A crash between the append and the insert can leave a duplicate row, which readers remove by `event_id`. |\n| [BigQuery](../entities/BigQuery.md) through a committed Storage Write API stream | Row offsets give exactly-once appends within the stream. The default stream is at-least-once.[^bq-storage-write-api] | A replay through a different stream is not detected, so `event_id` stays in the table. |\n| [BigQuery](../entities/BigQuery.md) through a BigQuery subscription | Pub/Sub writes rows without consumer code and without exactly-once delivery, so readers deduplicate on `event_id`.[^pubsub-exactly-once] | A row that cannot be written is negatively acknowledged and can be forwarded to a dead-letter topic with an error attribute.[^pubsub-bigquery-subscriptions] |\n\nThe second row is the loader design in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md): a `processed_events` ledger with a primary key on `event_id`, and a deduplicating view for readers that need exact counts.\n\nWhen the effect and the key live in the same [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) database, one transaction covers both:\n\n`​``sql\nBEGIN;\n\nINSERT INTO processed_events (event_id, received_at)\nVALUES (:event_id, now())\nON CONFLICT (event_id) DO NOTHING;\n\n-- Run the business change only when the insert above affected one row.\nUPDATE tenant_usage\nSET event_count = event_count + 1\nWHERE tenant_id = :tenant_id;\n\nCOMMIT;\n`​``\n\nRead-time deduplication in [BigQuery](../entities/BigQuery.md) keeps one row per key. The partition filter comes before the window function, so the query still satisfies [Partition Filter Enforcement Guardrail](Partition%20Filter%20Enforcement%20Guardrail.md):\n\n`​``sql\nSELECT *\nFROM analytics.events\nWHERE event_ts \u003e= TIMESTAMP_SUB(CURRENT_TIMESTAMP(), INTERVAL 1 DAY)\nQUALIFY ROW_NUMBER() OVER (PARTITION BY event_id ORDER BY event_ts) = 1;\n`​``\n\n## Dead-Letter Configuration\n\n- **Attach it to the subscription**: A dead-letter topic is a subscription property, with a maximum number of delivery attempts between 5 and 100.[^pubsub-dead-letter]\n- **Grant the forwarding roles**: The Pub/Sub service account needs permission to publish to the dead-letter topic and to acknowledge on the source subscription. Delivery attempts are counted only when these permissions are in place.[^pubsub-dead-letter]\n- **Give the dead-letter topic its own subscription**: A separate subscription receives the forwarded messages for analysis and replay.[^pubsub-dead-letter]\n- **Expect an approximate count**: Forwarding is best effort, so a message can arrive a few more times than the configured maximum. The idempotency key covers that gap.[^pubsub-dead-letter]\n- **Back off between attempts**: Subscriptions redeliver immediately by default. An exponential backoff policy, with delays between 0 and 600 seconds, gives a failing dependency time to recover.[^pubsub-retry-policy]\n- **Use the forwarding attributes**: Forwarded messages carry `CloudPubSubDeadLetterSourceSubscription` and `CloudPubSubDeadLetterSourceDeliveryCount`, which a replay tool can use to route messages back.[^pubsub-dead-letter]\n\nThe push subscription from the design brief, with five delivery attempts before forwarding:\n\n`​``bash\ngcloud pubsub subscriptions create loader-push \\\n  --topic=events-raw \\\n  --push-endpoint=LOADER_URL \\\n  --push-auth-service-account=PUSH_INVOKER_SERVICE_ACCOUNT \\\n  --ack-deadline=60 \\\n  --min-retry-delay=10s \\\n  --max-retry-delay=600s \\\n  --dead-letter-topic=events-dead-letter \\\n  --max-delivery-attempts=5\n`​``\n\n## Operational Signals\n\n- **Backlog age**: Alert on `subscription/oldest_unacked_message_age_by_region` to catch a consumer that is falling behind.[^pubsub-monitoring]\n- **Dead-letter volume**: Alert when `subscription/dead_letter_message_count` rises above zero.[^pubsub-monitoring]\n- **Duplicates absorbed**: Count skipped effects in the consumer. A sudden rise usually means the acknowledgment deadline is shorter than the processing time.\n- **Trace continuity**: Carry trace context in message attributes so a dead-lettered message can be tied back to the request that produced it, as described in [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Trade-offs\n\n- **Key storage grows**: Prune ledger rows once they are older than the longest window in which a message could still be redelivered or replayed.\n- **Ordering multiplies duplicates**: On a subscription with ordering keys, redelivering one message also redelivers every later message for that key, even acknowledged ones.[^pubsub-ordering] An ordered consumer needs the key check more, not less.\n- **External side effects are not covered**: An email or a call to another API is outside the stored effect. Pass `event_id` to the downstream service as its idempotency token.\n- **A ledger adds a dependency**: Every delivery now needs the database. Cap consumer instances and pool connections so a burst of deliveries does not exhaust [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).\n\n## Related Notes\n\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery modes this pattern builds on.\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) is the source of the loader, ledger, and dead-letter settings used as examples here.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) relies on idempotent handlers so work retried during a rollback is safe.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) turns this pattern into a launch gate.\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md) shows where the consumer sits in the end-to-end flow.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 324.64, "y": 98.76, "z": -32.1}, {"id": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "label": "OpenTelemetry Trace Propagation Across Services", "baseName": "OpenTelemetry Trace Propagation Across Services", "group": "pattern", "color": "#FBBC04", "badge": "Pattern", "type": "pattern", "status": "stable", "updated": "", "tags": ["gcp/observability", "pattern/distributed-tracing", "opentelemetry/context-propagation"], "aliases": [], "inDegree": 13, "outDegree": 9, "degree": 22, "pagerank": 0.5792, "isOrphan": false, "excerpt": "OpenTelemetry is a vendor neutral framework for generating and exporting traces, metrics, and logs.[^otel docs] This pattern uses it to carry one W3C context from the first HTTP request through Cloud Run, across Pub/Sub, and into Cloud SQL for PostgreSQL, so C...", "markdown": "# OpenTelemetry Trace Propagation Across Services\n\nOpenTelemetry is a vendor-neutral framework for generating and exporting traces, metrics, and logs.[^otel-docs] This pattern uses it to carry one W3C `traceparent` context from the first HTTP request through [Cloud Run](../entities/Cloud%20Run.md), across [Pub/Sub](../entities/Cloud%20PubSub.md), and into [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), so Cloud Trace can show the whole path of an event as one trace.[^cloud-trace-docs]\n\n## Problem\n\n- **Each hop keeps its own telemetry**: Without a shared trace ID, latency and errors cannot be attributed across service boundaries.\n- **Asynchronous hops lose context**: HTTP instrumentation forwards headers automatically. A message broker and a database do not, unless the design carries the context for them.\n- **Partial traces mislead**: A trace that ends at the publish call suggests the request finished, while the consumer may still be retrying.\n\n## The Context\n\nThe `traceparent` header has four fields: a version, a 32-character trace ID, a 16-character parent span ID, and trace flags in which `01` means the parent sampled the span.[^cloud-trace-context]\n\n`​``text\ntraceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01\n`​``\n\nOpenTelemetry's default propagator reads and writes this header.[^otel-context-propagation] Google Cloud services that propagate trace context typically accept both `traceparent` and the older `X-Cloud-Trace-Context` header. New code should send `traceparent` and treat the older header as a fallback.[^cloud-trace-context]\n\n## Hop-by-Hop Design\n\n`​``mermaid\nsequenceDiagram\n  participant Client as Client\n  participant Run as Cloud Run API\n  participant Topic as Pub/Sub topic\n  participant Worker as Consumer\n  participant SQL as Cloud SQL\n  participant Trace as Cloud Trace\n  Client-\u003e\u003eRun: HTTP request with traceparent\n  Run-\u003e\u003eTopic: Publish with context attribute\n  Topic-\u003e\u003eWorker: Deliver message\n  Note over Worker: Extract context, start process span\n  Worker-\u003e\u003eSQL: Query with traceparent comment\n  Run--\u003e\u003eTrace: Export spans\n  Worker--\u003e\u003eTrace: Export spans\n  SQL--\u003e\u003eTrace: Send query plan trace\n`​``\n\n| Hop | Carrier | Design rule |\n| :--- | :--- | :--- |\n| Client to [Cloud Run](../entities/Cloud%20Run.md) | HTTP `traceparent` header | Server instrumentation extracts the context and starts a server span. Cloud Run also records its own request spans, sampled at no more than 0.1 requests per second for each instance.[^run-tracing] |\n| [Cloud Run](../entities/Cloud%20Run.md) to [Pub/Sub](../entities/Cloud%20PubSub.md) | Message attribute | The publisher injects the context into a message attribute. Pub/Sub client libraries do this when tracing is enabled, using an attribute with the `googclient_` prefix.[^pubsub-otel-tracing] |\n| [Pub/Sub](../entities/Cloud%20PubSub.md) to consumer | Message attribute | The consumer extracts the creation context and starts a process span that links to it.[^otel-messaging-spans] |\n| Consumer to [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Client span and SQL comment | Database instrumentation starts a client span. Sqlcommenter adds `traceparent` to the statement as a comment, and query insights can then show the query inside the application trace.[^sql-query-insights] |\n| Every hop to logs | Structured log fields | Each service writes the trace and span identifiers into its log entries so they are linked to the trace.[^trace-log-link] |\n\n## Parent or Link Across the Queue\n\nThe messaging conventions use span links as the default way to correlate producers and consumers. A span can have only one parent, so links are the only structure that also works for batches and for several consumers of one message. When a handler processes a single message, the process span may instead use the creation context as its parent, which gives one continuous trace.[^otel-messaging-spans]\n\n- **Single-message handlers**: Use the creation context as the parent. The trace reads top to bottom from the HTTP request to the database write.\n- **Batch consumers**: Start one span for the batch and add a link for each message.\n- **Redeliveries**: Each delivery attempt starts a new process span tied to the same creation context. Retries and dead-lettering in [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) then appear as repeated spans instead of disappearing.\n\n## Sampling\n\n- **Decide once, at the edge**: Head sampling makes the decision as early as possible, without inspecting the whole trace.[^otel-sampling] Downstream services should follow the sampled flag they receive, so a trace is either complete or absent.\n- **Do not rely on platform spans alone**: Because Cloud Run limits the rate of the request spans it records, application-side sampling is what determines coverage for high-volume services.[^run-tracing]\n- **Keep errors visible**: Head sampling cannot guarantee that every failing trace is kept. Use tail sampling in a collector where that matters.[^otel-sampling]\n\n## Implementation Notes\n\n- **One propagator everywhere**: Configure W3C trace context in every service. Mixed propagators break the chain at the first boundary.\n- **Keyless export**: Exporters authenticate with the identity attached to the workload, which needs the Cloud Trace agent role.[^pubsub-otel-tracing] No key file is involved, in line with [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Name the revision**: Add the service name and the Cloud Run revision as resource attributes so canary traffic can be compared in [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Keep payloads out**: Put identifiers in span attributes, never message bodies, credentials, or personal data.\n- **Test the chain**: Send one synthetic request and confirm that a single trace contains the server span, the publish span, the process span, and the database client span.\n\n## Trade-offs\n\n- **Instrumentation coverage varies**: Sqlcommenter supports specific frameworks and drivers. Statements issued outside them carry no trace comment.[^sql-query-insights]\n- **Long gaps stretch traces**: A message that waits in a backlog makes a parent-child trace very long. Links keep producer and consumer traces separate and still navigable.\n- **Older services need an update**: A service that only understands `X-Cloud-Trace-Context` should be changed to prefer `traceparent`.[^cloud-trace-context]\n\n## Related Notes\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) sets the goal this pattern meets: one trace from the client request to the warehouse write.\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery paths that carry the context.\n- [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) uses the trace to explain retries.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) uses per-revision traces as rollout evidence.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) requires one end-to-end trace before launch.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 185.37, "y": 336.71, "z": 75.33}, {"id": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "label": "Partition Filter Enforcement Guardrail", "baseName": "Partition Filter Enforcement Guardrail", "group": "pattern", "color": "#FBBC04", "badge": "Pattern", "type": "pattern", "status": "stable", "updated": "", "tags": ["gcp/data", "pattern/governance", "bigquery/partitioning"], "aliases": [], "inDegree": 10, "outDegree": 6, "degree": 16, "pagerank": 0.5322, "isOrphan": false, "excerpt": "Setting on a partitioned BigQuery table makes the engine reject any query that has no usable filter on the partitioning column. The guardrail turns a team convention (\"always filter by date\") into a rule that is enforced at query time. Partitioning helps only ...", "markdown": "# Partition Filter Enforcement Guardrail\n\nSetting `require_partition_filter` on a partitioned [BigQuery](../entities/BigQuery.md) table makes the engine reject any query that has no usable filter on the partitioning column. The guardrail turns a team convention (\"always filter by date\") into a rule that is enforced at query time.\n\n## Problem\n\n- **Partitioning helps only when queries use it**: A query without a predicate on the partitioning column reads every partition, however well the table is laid out.\n- **Regressions are silent**: A dashboard, a scheduled query, or an ad hoc exploration can drop the date filter and still return correct results, only slower and over far more data.\n- **Review does not scale**: Code review catches some unfiltered queries in pipelines. It never sees queries typed into a console or generated by a tool.\n\n## Solution\n\nEnable the option when the table is created:[^bq-create-partitioned]\n\n`​``sql\nCREATE TABLE analytics.events\n(\n  event_id   STRING    NOT NULL,\n  event_ts   TIMESTAMP NOT NULL,\n  tenant_id  STRING    NOT NULL,\n  event_type STRING    NOT NULL,\n  session_id STRING,\n  payload    JSON\n)\nPARTITION BY DATE(event_ts)\nCLUSTER BY tenant_id, event_type\nOPTIONS (\n  require_partition_filter = TRUE,\n  partition_expiration_days = 400\n);\n`​``\n\nOr add it to an existing partitioned table:[^bq-manage-partitioned]\n\n`​``sql\nALTER TABLE analytics.events\nSET OPTIONS (require_partition_filter = TRUE);\n`​``\n\nAfter that, a query with no qualifying predicate fails with an error stating that the table cannot be queried without a filter that can be used for partition elimination. The requirement also applies to views and materialized views that reference the table.[^bq-query-partitioned]\n\n## What Counts as a Filter\n\nEvery query must include at least one predicate that references only the partitioning column.[^bq-manage-partitioned] For ingestion-time partitioned tables, the predicate uses the `_PARTITIONTIME` or `_PARTITIONDATE` pseudocolumn.[^bq-query-partitioned]\n\n| Predicate on `analytics.events` | Outcome |\n| :--- | :--- |\n| `WHERE event_ts \u003e= TIMESTAMP('[..]')` | Accepted. Only matching partitions are read. |\n| `WHERE event_ts \u003e= TIMESTAMP('[..]') AND tenant_id = 'tenant-042'` | Accepted. Clustering narrows the read further. |\n| `WHERE tenant_id = 'tenant-042'` | Rejected. No predicate on the partitioning column. |\n| `WHERE event_ts \u003e= TIMESTAMP('[..]') OR tenant_id = 'tenant-042'` | Rejected. The predicate does not reference only the partitioning column. |\n\n## Why It Contradicts the Legacy Layout\n\n[Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) treats a full table scan as the normal access path: there is no partitioning column, so every reader scans the whole history. This guardrail takes the opposite position and makes an unfiltered scan an error. The two cannot be applied to the same table, which is why the relationship is recorded as a contradiction rather than a refinement.\n\nMoving from one to the other is a migration, not a setting. [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records the route taken for the legacy table in this vault:\n\n- **Rebuild the table as partitioned and clustered**, with the option set, following [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md).\n- **Backfill history** into the new table and point writers at it.\n- **Repoint readers through a compatibility view**. Because the requirement also applies to views, each query through the view now has to carry a date filter.\n- **Retire the legacy table** once the row counts of the two tables match.\n\n## Rollout on Existing Tables\n\n- **Inventory**: List base tables that do not yet have the option, using the `TABLE_OPTIONS` view.[^bq-table-options]\n- **Observe**: Find the queries that would start failing, using the job history that [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) already reads.\n- **Enforce**: Apply the `ALTER TABLE` statement table by table, starting with the largest.\n- **Retain**: Add `partition_expiration_days` so old partitions are removed automatically.[^bq-manage-partitioned]\n\n`​``sql\nSELECT\n  t.table_schema,\n  t.table_name\nFROM\n  analytics.INFORMATION_SCHEMA.TABLES AS t\nLEFT JOIN\n  analytics.INFORMATION_SCHEMA.TABLE_OPTIONS AS o\n  ON o.table_schema = t.table_schema\n  AND o.table_name = t.table_name\n  AND o.option_name = 'require_partition_filter'\nWHERE\n  t.table_type = 'BASE TABLE'\n  AND COALESCE(o.option_value, 'false') != 'true'\nORDER BY\n  t.table_name;\n`​``\n\n## Trade-offs\n\n- **A filter is required, a narrow filter is not**: `WHERE event_ts \u003e TIMESTAMP('1970-01-01')` satisfies the rule and still reads everything. Pair the guardrail with [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) to see how much each query actually scans. The governance notes add a second limit for the same reason: scheduled queries and dashboard connections set a maximum bytes billed value, so an over-wide query fails instead of running.\n- **Existing queries break at once**: Turning the option on fails every unfiltered reader immediately. Stage the change and announce it.\n- **Small or short-lived tables may not need it**: Reference tables that are read in full by design can leave the option off. Whether a short-lived sandbox dataset needs the rule is an open item in the governance notes.\n- **Full-history jobs stay possible**: A backfill or training job can pass an explicit wide range. The intent is then visible in the SQL instead of implied by omission.\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) defines the layout this guardrail protects.\n- [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures whether queries prune in practice.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records the rule that every partitioned table in the `analytics` dataset sets this option.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) lists the guardrail as a launch gate.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 149.08, "y": 384.58, "z": 81.16}, {"id": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "label": "Revision Traffic Splitting and Canary Rollback", "baseName": "Revision Traffic Splitting and Canary Rollback", "group": "pattern", "color": "#FBBC04", "badge": "Pattern", "type": "pattern", "status": "stable", "updated": "", "tags": ["gcp/compute", "pattern/release-engineering", "architecture/serverless"], "aliases": [], "inDegree": 10, "outDegree": 9, "degree": 19, "pagerank": 0.4245, "isOrphan": false, "excerpt": "Every deployment to Cloud Run creates a new revision. This pattern releases that revision with no traffic, shifts a small share of requests to it, and moves forward only while health signals stay inside the service level objective. Rolling back is a routing ch...", "markdown": "# Revision Traffic Splitting and Canary Rollback\n\nEvery deployment to [Cloud Run](../entities/Cloud%20Run.md) creates a new revision. This pattern releases that revision with no traffic, shifts a small share of requests to it, and moves forward only while health signals stay inside the service-level objective. Rolling back is a routing change, not a rebuild.\n\n## Problem\n\n- **All-at-once releases expose every user**: A regression that reaches 100 percent of traffic immediately becomes an incident.\n- **Probes prove readiness, not correctness**: Startup, liveness, and readiness probes tell Cloud Run when an instance can start, must restart, or should receive traffic.[^run-health-checks] They do not show whether the new code returns more errors or responds more slowly under real requests.\n- **Slow rollbacks extend incidents**: A rollback that needs a new build and deploy takes minutes that a routing change does not.\n\n## Solution\n\n`​``mermaid\nflowchart TD\n  Deploy[Deploy revision with no traffic] --\u003e Smoke{Smoke test on tag URL passes?}\n  Smoke --\u003e|No| Stop[Stop and fix forward]\n  Smoke --\u003e|Yes| Canary[Shift 5 percent to canary]\n  Canary --\u003e Gate{Error ratio and latency within SLO?}\n  Gate --\u003e|Yes| Promote[Step to 25, 50, then 100 percent]\n  Gate --\u003e|No| Rollback[Route 100 percent to stable revision]\n`​``\n\n- **Deploy dark**: Deploy with `--no-traffic` and a tag. The tag gives the revision its own URL, so it can be tested directly without serving production requests.[^run-rollouts]\n- **Shift a small share**: Assign a low percentage, for example 5 percent, to the tagged revision. Changing the split does not require a redeploy.[^run-rollouts]\n- **Hold at the gate**: Keep the split for a fixed observation window and compare the canary with the stable revision. The rollout in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) holds each step for 15 minutes and watches the error rate and the 95th percentile latency of the new revision.\n- **Promote in steps**: Repeat the gate at each increment until the canary serves all traffic.\n- **Roll back by routing**: Send 100 percent of traffic to the previous revision by name. Requests already in flight are not dropped during the change.[^run-rollouts]\n\n`​``bash\n# 1. Deploy the candidate without traffic and tag it for smoke tests.\ngcloud run deploy events-ingest --image IMAGE_URL --no-traffic --tag canary\n\n# 2. Send 5 percent of requests to the tagged revision.\ngcloud run services update-traffic events-ingest --to-tags canary=5\n\n# 3a. Promote after the gate passes.\ngcloud run services update-traffic events-ingest --to-tags canary=100\n\n# 3b. Or roll back to the last known good revision.\ngcloud run services update-traffic events-ingest --to-revisions STABLE_REVISION=100\n`​``\n\n## Health Gate\n\n| Signal | Where it comes from | Example rollback trigger |\n| :--- | :--- | :--- |\n| Instance readiness | Startup and readiness probes on the revision[^run-health-checks] | The revision never becomes ready, or instances keep leaving rotation |\n| Server error ratio | Request count for the `cloud_run_revision` resource, compared per revision[^run-monitoring] | The canary error ratio exceeds the stable revision by an agreed margin |\n| Latency | Request latencies for the same resource[^run-monitoring] | The canary 95th percentile crosses the objective |\n| Error budget | The service-level objective and its error budget in service monitoring[^slo-monitoring] | The budget is consumed faster than the agreed rate during the rollout |\n| Downstream pressure | Connection counts on [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) and backlog age on [Pub/Sub](../entities/Cloud%20PubSub.md) | Either grows only after the traffic shift |\n\nThe margins and window lengths are team decisions derived from the service's own objective. They are not platform defaults.\n\n## Automating the Gate\n\nCloud Deploy can run the same sequence as a pipeline. Its canary strategy creates one phase per percentage increment plus a final stable phase, lets Cloud Run split traffic between the old and new revisions, and can run a verify job in each phase.[^deploy-canary] Keep the manual commands above documented as the break-glass path.\n\n## Preconditions and Trade-offs\n\n- **Schema changes must be backward compatible**: Both revisions run at the same time against the same [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) database. Add columns first, switch readers and writers, and remove old columns in a later release.\n- **Handlers must be idempotent**: A request or event retried during a rollback may be handled by either revision. [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) makes that safe.\n- **The split is per request**: One user can reach both revisions during a rollout, so responses must stay compatible. Session affinity changes how the split behaves and should be tested on purpose.[^run-rollouts]\n- **Low traffic weakens the signal**: A 5 percent share of a few requests per minute says little. Lengthen the window or drive synthetic requests at the tag URL.\n- **Traces need the revision name**: Record the `K_REVISION` environment variable as a resource attribute so canary spans can be filtered, as described in [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Related Notes\n\n- [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) explains revisions and request-driven scaling.\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) is the source of the four-step rollout used as the example here.\n- [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) compares this rollout model with Kubernetes rolling updates.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) requires a tested rollback before launch.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 71.55, "y": 64.0, "z": 4.6}, {"id": "wiki/patterns/index.md", "label": "Architectural Patterns", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 1, "outDegree": 6, "degree": 7, "pagerank": 0.0188, "isOrphan": false, "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). Idempotent Event Consumer and Dead Letter Queue: Pair a deduplication key with a dead letter topic so at least once Pub/Sub delivery produces exactly one durable effect in Cloud SQL for Postgre...", "markdown": "# Architectural Patterns\n\nOKF v0.3 subdirectory index for `wiki/patterns/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md): Pair a deduplication key with a dead-letter topic so at-least-once Pub/Sub delivery produces exactly one durable effect in Cloud SQL for PostgreSQL or BigQuery.\n- [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md): Carry one W3C traceparent context from the first HTTP request through Cloud Run, across Pub/Sub, and into Cloud SQL for PostgreSQL so a single trace shows the whole path of an event.\n- [Partition Filter Enforcement Guardrail](Partition%20Filter%20Enforcement%20Guardrail.md): Set require_partition_filter on large partitioned BigQuery tables so the engine rejects any query that cannot prune partitions.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md): Release each Cloud Run revision with no traffic, shift requests to it in small steps, and return to the last good revision when health signals leave the service-level objective.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -128.29, "y": 86.13, "z": -101.99}, {"id": "raw/bigquery-governance-notes.md", "label": "BigQuery Governance Notes", "baseName": "bigquery-governance-notes", "group": "raw", "color": "#5F6368", "badge": "Raw", "type": "raw-source", "status": "stable", "updated": "", "tags": ["raw/working-notes", "gcp/bigquery", "governance/data"], "aliases": [], "inDegree": 3, "outDegree": 0, "degree": 3, "pagerank": 0.0677, "isOrphan": false, "excerpt": "Illustrative sample source for the starter vault. The dataset names, table names, team names, and thresholds are fictional. Field Value : : Document type Working notes from a governance review Authoring team Data platform team Review state Agreed, pending roll...", "markdown": "# BigQuery Governance Notes\n\n\u003e Illustrative sample source for the starter vault. The dataset names, table names, team names, and thresholds are fictional.\n\n| Field | Value |\n| :--- | :--- |\n| Document type | Working notes from a governance review |\n| Authoring team | Data platform team |\n| Review state | Agreed, pending rollout |\n| Scope | Datasets `analytics`, `staging`, and `sandbox` in the analytics project |\n\n## 1. Why This Review Happened\n\nTwo symptoms triggered the review. Dashboard queries against the event history had become slow and read far more data than their date filters implied. And nobody could say with confidence who was allowed to read user-level columns. Both trace back to the same table.\n\n## 2. Finding: The Legacy Daily Batch Table\n\n`analytics.events_daily_batch` is an unpartitioned table that a batch load appends to once a night. It has grown for three years. Because it has neither partitions nor clustering, a query that asks for yesterday reads the same bytes as a query that asks for everything.\n\n**Decision:** the table is deprecated. `analytics.events`, partitioned by day and fed by the streaming pipeline, replaces it.\n\nRetirement steps:\n\n1. Backfill history into `analytics.events` with an `INSERT ... SELECT` from the legacy table.\n2. Repoint dashboards to a compatibility view, `analytics.events_daily_batch_v`, that selects from the new table. Readers move without rewriting every query, but each query now has to carry a date filter.\n3. Run both tables side by side for 30 days and compare daily row counts.\n4. Stop the nightly load, then delete the legacy table.\n\n## 3. Table Layout Rules\n\n- **R1.** Any table in `analytics` that holds events or facts is partitioned on the date or timestamp column that queries filter by most often. Daily granularity is the default. Hourly granularity is allowed only when queries routinely target a few hours of data.[^bq-partitioned-tables]\n- **R2.** Tables are clustered on up to four columns, ordered from the most frequently filtered to the least. For event tables that is `tenant_id`, then `event_type`.[^bq-clustered-tables]\n- **R3.** Every partitioned table in `analytics` sets `require_partition_filter`. A query that omits a filter on the partitioning column fails with an error and does not scan the table.[^bq-query-partitioned]\n- **R4.** Raw event partitions expire after 400 days.[^bq-manage-partitioned] Tables in `sandbox` expire after 7 days through the dataset's default table expiration.\n\n## 4. Scan Guardrails\n\n- **R5.** Scheduled queries and dashboard connections set a maximum bytes billed value. A query that would read more than the limit fails and does not run.\n- **R6.** The project sets a daily query usage quota at project level and a second one per user.[^bq-custom-quotas]\n- **R7.** A pruning check runs weekly. It reads `INFORMATION_SCHEMA.JOBS` for the last 7 days, finds the queries that referenced `analytics.events`, and lists the jobs with the highest bytes processed together with the submitting user. The view keeps job history for 180 days, so the same check can also produce a trend line.[^bq-jobs-view]\n\n## 5. Access Control\n\n- **R8.** Access is granted to groups at dataset level, never to individuals at table level. Analysts get read access to `analytics`. Only pipeline service accounts can write.\n- **R9.** Columns that identify a person (`user_id`, `ip_address`, `email`) carry policy tags. Only members of the privacy-reviewed group can read them. Everyone else can still query the remaining columns.[^bq-column-security]\n- **R10.** Tenant-facing reports read through row-level access policies that filter on `tenant_id`.[^bq-row-security]\n- **R11.** Pipelines authenticate with the service identity attached to their runtime. Service account keys are not issued for warehouse access.\n\n## 6. Attribution\n\n- **R12.** Datasets and query jobs carry `team`, `env`, and `data_domain` labels, so usage in the job history can be grouped by owner.\n\n## 7. Open Items\n\n1. Should the pruning check fail a deployment when a new scheduled query scans more than an agreed number of partitions, or should it only report?\n2. Does `sandbox` need the partition filter rule, given its 7-day expiry?\n3. Who owns the policy tag taxonomy once the privacy review group is formed?", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -75.56, "y": -80.38, "z": -213.4}, {"id": "raw/event-analytics-design-brief.md", "label": "Event Analytics Platform Design Brief", "baseName": "event-analytics-design-brief", "group": "raw", "color": "#5F6368", "badge": "Raw", "type": "raw-source", "status": "stable", "updated": "", "tags": ["raw/design-brief", "gcp/architecture", "architecture/event-driven"], "aliases": [], "inDegree": 3, "outDegree": 0, "degree": 3, "pagerank": 0.0665, "isOrphan": false, "excerpt": "Illustrative sample source for the starter vault. The platform, the team names, and every figure are fictional. They exist only to give the compiled wiki notes something concrete to cite. Field Value : : Document type Design brief, pre implementation Authoring...", "markdown": "# Event Analytics Platform Design Brief\n\n\u003e Illustrative sample source for the starter vault. The platform, the team names, and every figure are fictional. They exist only to give the compiled wiki notes something concrete to cite.\n\n| Field | Value |\n| :--- | :--- |\n| Document type | Design brief, pre-implementation |\n| Authoring team | Cloud platform team |\n| Review state | Accepted for build |\n| Scope | Ingestion, delivery, enrichment, and analytical storage for product events |\n\n## 1. Context\n\nProduct teams emit page-view, cart, and order events from web and mobile clients. Today a nightly batch job copies those events into the warehouse, so dashboards run a day behind and each load appends to one large unpartitioned table. Analysts filter almost every query by date and tenant, yet each query reads the whole table.\n\nThis brief proposes a streaming path that makes an event queryable within a minute of arrival, and a storage layout where the data a query reads is proportional to the time range it asks for.\n\n## 2. Goals\n\n| ID | Goal | Target |\n| :--- | :--- | :--- |\n| G1 | Freshness | 95th percentile under 60 seconds from an accepted HTTP request to a queryable row |\n| G2 | Durability | No event lost once the ingest API has returned a success status |\n| G3 | Burst tolerance | Sustain 5,000 events per second and absorb 10x bursts lasting up to 15 minutes |\n| G4 | Bounded duplicates | At-least-once delivery end to end, with duplicates removable by `event_id` |\n| G5 | Keyless identity | No exported service account keys anywhere on the path |\n| G6 | Traceability | One trace from the client request through to the warehouse write |\n\nNon-goals: sub-second analytics, multi-region active-active serving, and replacing the transactional order database.\n\n## 3. Proposed Architecture\n\n`​``mermaid\nflowchart LR\n  Clients[\"Web and mobile clients\"] --\u003e Ingest[\"Ingest API (Cloud Run)\"]\n  Ingest --\u003e Topic[(\"Pub/Sub topic events-raw\")]\n  Topic --\u003e|push| Loader[\"Loader (Cloud Run)\"]\n  Topic --\u003e|pull| Sessionizer[\"Sessionizer (GKE Autopilot)\"]\n  Loader --\u003e Events[(\"BigQuery analytics.events\")]\n  Sessionizer --\u003e Sessions[(\"BigQuery analytics.sessions\")]\n  Loader --\u003e Ledger[(\"Cloud SQL processed_events\")]\n  Topic -.-\u003e|5 failed deliveries| DeadLetter[(\"Dead-letter topic\")]\n`​``\n\n### 3.1 Ingest API on Cloud Run\n\nA stateless HTTP service, `events-ingest`, validates each payload against the registered event schema, assigns an `event_id` when the client did not send one, and publishes the message to the `events-raw` topic. It returns a success status only after Pub/Sub has acknowledged the publish call. That ordering is what makes G2 hold. Pub/Sub decouples the service that produces a message from the services that process it,[^pubsub-overview] so once a publish is acknowledged the event no longer depends on the ingest instance staying alive.\n\nThe service scales on request concurrency. Two instances stay warm during business hours to keep cold starts out of the freshness target, and the service scales to zero overnight.\n\n### 3.2 Delivery through Pub/Sub\n\nOne topic feeds two subscriptions:\n\n- `loader-push` is a push subscription. Pub/Sub delivers each message as an HTTP request to the loader and authenticates that request, so the loader can stay private and reject unauthenticated traffic.[^run-pubsub-tutorial]\n- `sessionizer-pull` is a pull subscription with message ordering enabled. The ingest API sets the ordering key to the session ID so that the events of one session arrive in the order they were published.[^pubsub-ordering]\n\nBoth subscriptions forward a message to the `events-dead-letter` topic after five failed delivery attempts, so a single malformed event can neither block the stream nor retry forever.[^pubsub-dead-letter] A separate subscription on the dead-letter topic keeps those messages for inspection and replay.\n\n### 3.3 Loader on Cloud Run\n\nThe loader converts each pushed message into a row and appends it to `analytics.events` through the BigQuery Storage Write API. It answers with a success status only after the append succeeds. Any other response makes Pub/Sub deliver the message again.\n\nBecause delivery is at-least-once, the loader treats `event_id` as an idempotency key and keeps a `processed_events` ledger in Cloud SQL for PostgreSQL with a primary key on `event_id`. For every delivery it:\n\n1. Looks up the `event_id` in the ledger. If the ID is present, it acknowledges the message and stops.\n2. Appends the row to BigQuery.\n3. Inserts the `event_id` into the ledger.\n4. Returns a success status, which acknowledges the message.\n\nA crash between steps 2 and 3 can still produce a duplicate row. The team accepts that window. Consumers that need exact counts read through a view that keeps one row per `event_id`.\n\n### 3.4 Sessionizer on GKE Autopilot\n\nThe sessionizer groups events into sessions that close after 30 minutes of inactivity and writes one row per closed session to `analytics.sessions`. It holds open sessions in memory, keeps a long-lived streaming pull connection, and scales on subscription backlog instead of HTTP request rate. Those three properties fit a Kubernetes Deployment better than a request-driven service, so it runs on a GKE Autopilot cluster.\n\n### 3.5 Analytical Storage in BigQuery\n\n`analytics.events` is partitioned by day on `event_ts` and clustered by `tenant_id`, then `event_type`. Queries must filter on the partitioning column, and partitions expire after 400 days. A query that filters on a date range then reads only the matching partitions and skips the rest of the table.[^bq-partitioned-tables]\n\n### 3.6 Identity\n\nEvery service runs as its own service account and holds only the roles it needs. The ingest API can publish to one topic. The loader can append to one dataset and connect to one database. No service account keys are created:\n\n- Cloud Run services use the service identity attached to the service.\n- Pods on GKE use Workload Identity Federation for GKE.\n- The loader signs in to PostgreSQL with IAM database authentication.\n- The deployment pipeline exchanges its own OIDC token for short-lived Google Cloud credentials through Workload Identity Federation.[^iam-wif]\n\n### 3.7 Rollout\n\nEach Cloud Run deployment creates a new revision that receives no traffic at first. Traffic then moves in four steps (5, 25, 50, and 100 percent) with a 15-minute hold at each step. If the error rate or the 95th percentile latency of the new revision breaches its objective during a hold, all traffic returns to the previous revision.[^run-rollouts]\n\n### 3.8 Observability\n\nAll three services are instrumented with OpenTelemetry and export spans to Cloud Trace. The ingest API starts a trace for every request and copies the W3C trace context into the Pub/Sub message attributes. The loader and the sessionizer continue that trace when they process the message, so a single trace shows the HTTP request, the publish, the delivery, and the warehouse write.\n\n## 4. Runtime Decision\n\n| Component | Runtime | Deciding factors |\n| :--- | :--- | :--- |\n| Ingest API | Cloud Run | Stateless, request-driven, bursty, benefits from scaling to zero |\n| Loader | Cloud Run | Stateless, one push request per message, scales with delivery rate |\n| Sessionizer | GKE Autopilot | In-memory state, streaming pull, backlog-based autoscaling |\n\nThe rule the team adopted: start on Cloud Run, and move a component to GKE Autopilot only when it needs something Cloud Run does not offer for that workload shape.\n\n## 5. Risks and Open Questions\n\n1. **Connection pressure on PostgreSQL.** A burst can add many loader instances at once, and each one holds database connections. The loader caps its maximum instance count and uses a small connection pool per instance.\n2. **Hot ordering keys.** Publish throughput per ordering key is limited, so one runaway session could lag behind. Session IDs should spread load evenly, but this needs a load test.\n3. **Exactly-once delivery.** Pub/Sub offers exactly-once delivery on pull subscriptions. The team will evaluate whether enabling it for the sessionizer removes the need for application-level deduplication there.\n4. **BigQuery subscription.** A subscription that writes straight to a BigQuery table could replace the loader for the raw table. It was set aside for now because the loader also validates and reshapes payloads.\n5. **Cloud Run worker pools.** Cloud Run also has a worker pool resource type for pull-based background work.[^run-overview] It was not evaluated for this brief. If it meets the sessionizer's state and scaling needs, the runtime decision in section 4 should be revisited.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 206.56, "y": -344.57, "z": -131.73}], "edges": [{"source": "index.md", "target": "purpose.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "log.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "raw/event-analytics-design-brief.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "raw/bigquery-governance-notes.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "raw/event-analytics-design-brief.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "raw/bigquery-governance-notes.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "log.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "wiki/concepts/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "wiki/entities/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "wiki/patterns/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "wiki/sources/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "wiki/synthesis/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "raw/bigquery-governance-notes.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "raw/event-analytics-design-brief.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/index.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/index.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/entities/Cloud Run.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/entities/Cloud Run.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/entities/Cloud Run.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "SUPERSEDES", "color": "#FBBC04"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "SUPERSEDES", "color": "#FBBC04"}, {"source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/index.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/index.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/index.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "CONTRADICTS", "color": "#EA4335"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}]};
+     const INITIAL_GRAPH_DATA = {"vaultPath": "[CWD]/examples/starter-vault", "cePatternsPath": "[CWD]/home/shared-okf-patterns", "vaultName": "starter-vault", "hasRemoteTier": false, "hasSampleVault": false, "isSampleMode": false, "isStarterVault": false, "categories": {"entity": {"label": "Entities (Services \u0026 Tech)", "color": "#4285F4", "badge": "Entity"}, "concept": {"label": "Concepts (Architecture)", "color": "#34A853", "badge": "Concept"}, "pattern": {"label": "Patterns (Heuristics)", "color": "#FBBC04", "badge": "Pattern"}, "synthesis": {"label": "Synthesis (Analyses)", "color": "#00ACC1", "badge": "Synthesis"}, "ce_pattern": {"label": "shared-okf-patterns (Sanitized Shared)", "color": "#10B981", "badge": "shared-okf-patterns"}, "remote_tier": {"label": "Remote Tier (OKF Bundles)", "color": "#A142F4", "badge": "Remote Tier"}, "source": {"label": "Sources (Ingested)", "color": "#78909C", "badge": "Source"}, "anchor": {"label": "Vault Anchors \u0026 Indexes", "color": "#EA4335", "badge": "Anchor"}, "raw": {"label": "Raw Documents (raw/)", "color": "#5F6368", "badge": "Raw"}}, "epistemicTypes": {"CORROBORATES": {"label": "CORROBORATES (Validated)", "color": "#34A853"}, "COMPLEMENTS": {"label": "COMPLEMENTS (Paired)", "color": "#4285F4"}, "EXTENDS": {"label": "EXTENDS (Specializes)", "color": "#00ACC1"}, "CONTRADICTS": {"label": "CONTRADICTS (Trade-Off)", "color": "#EA4335"}, "SUPERSEDES": {"label": "SUPERSEDES (Replaces)", "color": "#FBBC04"}, "LINKS_TO": {"label": "LINKS_TO (Wikilink)", "color": "#94a3b8"}}, "customerNames": ["Northwind", "AcmeCorp", "Fabrikam", "Contoso"], "stats": {"totalFiles": 32, "wikiNotes": 30, "totalEdges": 295, "orphanNotes": 0, "categoryCounts": {"entity": 5, "concept": 7, "pattern": 4, "synthesis": 3, "ce_pattern": 0, "remote_tier": 0, "source": 2, "anchor": 9, "raw": 2}, "edgeTypeCounts": {"CORROBORATES": 8, "COMPLEMENTS": 39, "EXTENDS": 8, "CONTRADICTS": 1, "SUPERSEDES": 2, "LINKS_TO": 237}}, "tags": [{"tag": "architecture/event-driven", "count": 6}, {"tag": "entity/product", "count": 5}, {"tag": "gcp/compute", "count": 5}, {"tag": "gcp/architecture", "count": 4}, {"tag": "gcp/data", "count": 4}, {"tag": "architecture/containers", "count": 3}, {"tag": "gcp/bigquery", "count": 3}, {"tag": "gcp/messaging", "count": 3}, {"tag": "architecture/serverless", "count": 2}, {"tag": "gcp/kubernetes", "count": 2}, {"tag": "governance/data", "count": 2}, {"tag": "anti-pattern/full-table-scan", "count": 1}, {"tag": "architecture/analytics", "count": 1}, {"tag": "architecture/observability", "count": 1}, {"tag": "bigquery/partitioning", "count": 1}, {"tag": "bigquery/storage-layout", "count": 1}, {"tag": "gcp/analytics", "count": 1}, {"tag": "gcp/databases", "count": 1}, {"tag": "gcp/observability", "count": 1}, {"tag": "gcp/operations", "count": 1}, {"tag": "gcp/postgresql", "count": 1}, {"tag": "gcp/security", "count": 1}, {"tag": "gcp/serverless", "count": 1}, {"tag": "lifecycle/deprecated", "count": 1}, {"tag": "observability/query-audit", "count": 1}, {"tag": "okf/attested-computation", "count": 1}, {"tag": "okf/teleology", "count": 1}, {"tag": "opentelemetry/context-propagation", "count": 1}, {"tag": "operations/managed-infrastructure", "count": 1}, {"tag": "pattern/distributed-tracing", "count": 1}, {"tag": "pattern/governance", "count": 1}, {"tag": "pattern/release-engineering", "count": 1}, {"tag": "pattern/reliability", "count": 1}, {"tag": "raw/design-brief", "count": 1}, {"tag": "raw/working-notes", "count": 1}, {"tag": "reliability/backpressure", "count": 1}, {"tag": "security/identity", "count": 1}, {"tag": "security/keyless", "count": 1}, {"tag": "source/design-brief", "count": 1}, {"tag": "source/working-notes", "count": 1}, {"tag": "synthesis/decision-matrix", "count": 1}, {"tag": "synthesis/production-readiness", "count": 1}, {"tag": "synthesis/serverless", "count": 1}, {"tag": "vault/anchor", "count": 1}], "nodes": [{"id": "index.md", "label": "Google Cloud Architecture Starter Vault", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 7, "outDegree": 26, "degree": 33, "pagerank": 0.1156, "isOrphan": false, "excerpt": "A clean room Open Knowledge Format ( ) vault demonstrating end to end knowledge compilation from immutable briefs into interlinked notes ready for , , and the interactive 2D/3D WebGL graph ( ). Layer 0 Anchor : Starter Vault Purpose and Teleology ( ) Wiki Dire...", "markdown": "# Google Cloud Architecture Starter Vault\n\nA clean-room **Open Knowledge Format (`OKF v0.3`)** vault demonstrating end-to-end knowledge compilation from immutable `raw/` briefs into interlinked `wiki/` notes ready for `vault-lint`, `vault-query`, and the interactive 2D/3D WebGL graph (`vault-graph`).\n\n- **Layer 0 Anchor**: [Starter Vault Purpose and Teleology](purpose.md) (`purpose.md`)\n- **Wiki Directory**: [Wiki Index](wiki/index.md) (`wiki/index.md`, OKF v0.3 §8 progressive-disclosure subdirectory indexes)\n- **Audit Log**: [Audit Log](log.md) (`log.md`)\n\n## Raw Sources (`raw/`)\n\n| Source Brief | Domain | Summary |\n| :--- | :--- | :--- |\n| [Event Analytics Platform Design Brief](raw/event-analytics-design-brief.md) | Design Brief | Illustrative design brief for a streaming event analytics platform ingesting product events through Cloud Run and Pub/Sub into partitioned BigQuery tables. |\n| [BigQuery Governance Notes](raw/bigquery-governance-notes.md) | Governance Review | Illustrative governance review working notes covering BigQuery table layout rules, scan guardrails, access control, and legacy batch table retirement. |\n\n## Source Summaries (`wiki/sources/`)\n\n| Source Summary | Domain | Summary |\n| :--- | :--- | :--- |\n| [Event Analytics Design Brief Summary](wiki/sources/Event%20Analytics%20Design%20Brief%20Summary.md) | Architecture Brief | Distilled summary of the streaming event analytics brief: Cloud Run ingest, Pub/Sub delivery, idempotent loader, GKE Autopilot sessionizer, and BigQuery storage. |\n| [BigQuery Governance Notes Summary](wiki/sources/BigQuery%20Governance%20Notes%20Summary.md) | Data Governance | Distilled summary of BigQuery governance rules (R1-R12), scan guardrails, access policies, and retirement of the legacy daily batch table. |\n\n## Entities (`wiki/entities/`)\n\n| Entity | Domain | Summary |\n| :--- | :--- | :--- |\n| [BigQuery](wiki/entities/BigQuery.md) | Data Analytics | Google Cloud's serverless data platform for SQL analytics with partitioned and clustered tables, streaming ingestion, and queryable job metadata. |\n| [Cloud PubSub](wiki/entities/Cloud%20PubSub.md) | Messaging | Asynchronous messaging service that decouples event producers from consumers through topics and push, pull, or export subscriptions. |\n| [Cloud Run](wiki/entities/Cloud%20Run.md) | Serverless Compute | Managed platform for running containers as request-driven services and run-to-completion jobs without managing servers or clusters. |\n| [Cloud SQL for PostgreSQL](wiki/entities/Cloud%20SQL%20for%20PostgreSQL.md) | Relational Database | Managed PostgreSQL service used as the transactional deduplication ledger behind an idempotent event consumer. |\n| [Google Kubernetes Engine](wiki/entities/Google%20Kubernetes%20Engine.md) | Managed Kubernetes | Managed Kubernetes service, offered in Autopilot and Standard modes, for workloads that need the full Kubernetes API. |\n\n## Core Concepts (`wiki/concepts/`)\n\n| Concept | Domain | Summary |\n| :--- | :--- | :--- |\n| [BigQuery Partitioning and Clustering](wiki/concepts/BigQuery%20Partitioning%20and%20Clustering.md) | Analytics | Table layout techniques that divide data by a partitioning column and sort storage blocks by clustering columns to reduce scanned bytes and latency. |\n| [BigQuery Partition Pruning Check](wiki/concepts/BigQuery%20Partition%20Pruning%20Check.md) | Attested Computation | OKF v0.3 SQL computation joining `INFORMATION_SCHEMA.JOBS` with `TABLE_STORAGE` to surface queries whose partition filters fail to prune. |\n| [Cloud Run Serverless Containers](wiki/concepts/Cloud%20Run%20Serverless%20Containers.md) | Compute | Request-driven container runtime for stateless services and run-to-completion jobs, scaling from zero without cluster operations. |\n| [Event-Driven PubSub Pipelines](wiki/concepts/Event-Driven%20PubSub%20Pipelines.md) | Messaging | Design principles for decoupling producers and consumers with Pub/Sub topics, push/pull delivery, ordering keys, dead-lettering, and backpressure. |\n| [GKE Autopilot](wiki/concepts/GKE%20Autopilot.md) | Kubernetes | GKE mode where Google Cloud provisions, scales, upgrades, and hardens nodes per pod request so teams operate workloads rather than VMs. |\n| [Legacy Unpartitioned Daily Batch Table](wiki/concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) | Analytics (Deprecated) | Deprecated layout (`status: deprecated`, `superseded_by` partitioned layout) where nightly batch appends force full-table scans. |\n| [Workload Identity Federation](wiki/concepts/Workload%20Identity%20Federation.md) | Security | Keyless authentication exchanging platform-issued OIDC, SAML, or Kubernetes credentials for short-lived Google Cloud tokens instead of JSON keys. |\n\n## Architectural Patterns (`wiki/patterns/`)\n\n| Pattern | Domain | Summary |\n| :--- | :--- | :--- |\n| [Idempotent Event Consumer and Dead-Letter Queue](wiki/patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) | Reliability | Pairs a transactional deduplication ledger with a dead-letter topic so at-least-once Pub/Sub delivery produces one durable effect. |\n| [OpenTelemetry Trace Propagation Across Services](wiki/patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) | Observability | Propagates one W3C `traceparent` context from HTTP ingest through Cloud Run and Pub/Sub into Cloud SQL for end-to-end Cloud Trace visibility. |\n| [Partition Filter Enforcement Guardrail](wiki/patterns/Partition%20Filter%20Enforcement%20Guardrail.md) | Governance | Enforces `require_partition_filter` on large partitioned BigQuery tables so unpruned full-table scan queries fail before execution. |\n| [Revision Traffic Splitting and Canary Rollback](wiki/patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) | Delivery | Deploys new Cloud Run revisions at zero traffic, shifts requests in stepped holds, and routes traffic back to the last good revision when health signals leave the SLO. |\n\n## Synthesis (`wiki/synthesis/`)\n\n| Synthesis | Domain | Summary |\n| :--- | :--- | :--- |\n| [Google Cloud Serverless Analytics Reference](wiki/synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md) | Reference Architecture | End-to-end streaming analytics blueprint connecting Cloud Run, Pub/Sub, GKE Autopilot, Cloud SQL for PostgreSQL, and partitioned BigQuery. |\n| [Cloud Run vs GKE Autopilot Decision Matrix](wiki/synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) | Decision Matrix | Criteria and illustrative workload mix for placing containerized services on Cloud Run versus GKE Autopilot. |\n| [Production Readiness and Observability Checklist](wiki/synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) | Operations | Five ordered launch gates covering keyless identity, end-to-end tracing, canary rollouts, duplicate-safe consumers, and bounded scans. |", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -56.36, "y": -70.52, "z": 98.54}, {"id": "log.md", "label": "log", "baseName": "log", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 2, "outDegree": 0, "degree": 2, "pagerank": 0.0117, "isOrphan": false, "excerpt": "migrate Upgraded the starter vault for full OKF v0.3 interoperability: rewrote all inter note links to RFC 3986 encoded relative Markdown links, added frontmatter free and progressive disclosure indexes (OKF v0.3 §8), and namespaced typed epistemic frontmatter...", "markdown": "# Audit Log\n\n## [..]\n\n- **migrate** | Upgraded the starter vault for full OKF v0.3 interoperability: rewrote all inter-note links to RFC 3986 `%20`-encoded relative Markdown links, added frontmatter-free `wiki/index.md` and `wiki/*/index.md` progressive-disclosure indexes (OKF v0.3 §8), and namespaced typed epistemic frontmatter keys under `x-kc-*` (OKF v0.3 §4.1); verified 0 errors, 0 warnings, and 0 info with the upstream OKF v0.3 validator (`--strict`).\n- **ingest** | Added two illustrative `raw/` sources (`Event Analytics Platform Design Brief` and `BigQuery Governance Notes`) and compiled `wiki/sources/` summaries.\n- **compile** | Expanded the starter vault to 21 OKF v0.3 wiki notes across `wiki/sources/` (2), `wiki/entities/` (5), `wiki/concepts/` (7, including `Attested Computation` and `status: deprecated` + `superseded_by`), `wiki/patterns/` (4), and `wiki/synthesis/` (3) with inline Mermaid diagrams and GFM tables.\n- **curate** | Created Layer 0 `purpose.md` teleology anchor, synchronized `index.md` across all 21 wiki notes and 2 raw sources, and verified strict OKF v0.3 conformance with `vault_lint.py` and the OKF v0.3 reference validator.\n\n## [..]\n\n- **init** | Scaffolded clean-room OKF v0.3 starter vault with initial `index.md`, `log.md`, 4 core reference concepts (including an Attested Computation), and 1 architecture synthesis note.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 48.77, "y": -92.31, "z": -65.14}, {"id": "purpose.md", "label": "Starter Vault Purpose and Teleology", "baseName": "purpose", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "teleology", "status": "stable", "updated": "", "tags": ["okf/teleology", "gcp/architecture", "vault/anchor"], "aliases": [], "inDegree": 1, "outDegree": 7, "degree": 8, "pagerank": 0.0, "isOrphan": false, "excerpt": "This Layer 0 anchor defines the scope and organizing questions for the Google Cloud Architecture Starter Vault , an illustrative clean room Open Knowledge Format ( ) bundle shipped with . The vault compiles two immutable briefs (Event Analytics Platform Design...", "markdown": "# Starter Vault Purpose and Teleology\n\nThis Layer 0 anchor defines the scope and organizing questions for the **Google Cloud Architecture Starter Vault**, an illustrative clean-room **Open Knowledge Format (`OKF v0.3`)** bundle shipped with `knowledge-compiler`.\n\n## Scope and Organizing Questions\n\nThe vault compiles two immutable `raw/` briefs ([Event Analytics Platform Design Brief](raw/event-analytics-design-brief.md) and [BigQuery Governance Notes](raw/bigquery-governance-notes.md)) into a 21-note `wiki/` knowledge graph designed to answer three architectural questions:\n\n1. **How do serverless ingestion, asynchronous delivery, stateful processing, and analytical storage compose cleanly?** Synthesized in [Google Cloud Serverless Analytics Reference](wiki/synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md).\n2. **When should a containerized service run on Cloud Run versus GKE Autopilot?** Synthesized in [Cloud Run vs GKE Autopilot Decision Matrix](wiki/synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md).\n3. **Which identity, observability, rollout, idempotency, and scan controls gate production launch?** Synthesized in [Production Readiness and Observability Checklist](wiki/synthesis/Production%20Readiness%20and%20Observability%20Checklist.md).\n\n## Layer Structure\n\n- **Layer 0 (Anchors)**: [Master Index](index.md), `purpose.md`, and [Audit Log](log.md) (`log.md` maintains reverse-chronological `## YYYY-MM-DD` entries with zero frontmatter per OKF v0.3 Section 9).\n- **Layer 1 (`raw/`)**: Immutable source briefs preserved verbatim as the factual baseline.\n- **Layer 2 (`wiki/`)**: Compiled `sources/` (2), `entities/` (5), `concepts/` (7, covering `Attested Computation` and `status: deprecated` + `superseded_by`), `patterns/` (4), and `synthesis/` (3), connected via OKF v0.3 standard relative Markdown links and namespaced `x-kc-*` 5-way typed epistemic edges (`x-kc-corroborates`, `x-kc-complements`, `x-kc-extends`, `x-kc-contradicts`, `x-kc-supersedes`).", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -16.94, "y": 97.02, "z": 110.52}, {"id": "raw/bigquery-governance-notes.md", "label": "BigQuery Governance Notes", "baseName": "bigquery-governance-notes", "group": "raw", "color": "#5F6368", "badge": "Raw", "type": "raw-source", "status": "stable", "updated": "", "tags": ["raw/working-notes", "gcp/bigquery", "governance/data"], "aliases": [], "inDegree": 3, "outDegree": 0, "degree": 3, "pagerank": 0.0677, "isOrphan": false, "excerpt": "Illustrative sample source for the starter vault. The dataset names, table names, team names, and thresholds are fictional. Field Value : : Document type Working notes from a governance review Authoring team Data platform team Review state Agreed, pending roll...", "markdown": "# BigQuery Governance Notes\n\n\u003e Illustrative sample source for the starter vault. The dataset names, table names, team names, and thresholds are fictional.\n\n| Field | Value |\n| :--- | :--- |\n| Document type | Working notes from a governance review |\n| Authoring team | Data platform team |\n| Review state | Agreed, pending rollout |\n| Scope | Datasets `analytics`, `staging`, and `sandbox` in the analytics project |\n\n## 1. Why This Review Happened\n\nTwo symptoms triggered the review. Dashboard queries against the event history had become slow and read far more data than their date filters implied. And nobody could say with confidence who was allowed to read user-level columns. Both trace back to the same table.\n\n## 2. Finding: The Legacy Daily Batch Table\n\n`analytics.events_daily_batch` is an unpartitioned table that a batch load appends to once a night. It has grown for three years. Because it has neither partitions nor clustering, a query that asks for yesterday reads the same bytes as a query that asks for everything.\n\n**Decision:** the table is deprecated. `analytics.events`, partitioned by day and fed by the streaming pipeline, replaces it.\n\nRetirement steps:\n\n1. Backfill history into `analytics.events` with an `INSERT ... SELECT` from the legacy table.\n2. Repoint dashboards to a compatibility view, `analytics.events_daily_batch_v`, that selects from the new table. Readers move without rewriting every query, but each query now has to carry a date filter.\n3. Run both tables side by side for 30 days and compare daily row counts.\n4. Stop the nightly load, then delete the legacy table.\n\n## 3. Table Layout Rules\n\n- **R1.** Any table in `analytics` that holds events or facts is partitioned on the date or timestamp column that queries filter by most often. Daily granularity is the default. Hourly granularity is allowed only when queries routinely target a few hours of data.[^bq-partitioned-tables]\n- **R2.** Tables are clustered on up to four columns, ordered from the most frequently filtered to the least. For event tables that is `tenant_id`, then `event_type`.[^bq-clustered-tables]\n- **R3.** Every partitioned table in `analytics` sets `require_partition_filter`. A query that omits a filter on the partitioning column fails with an error and does not scan the table.[^bq-query-partitioned]\n- **R4.** Raw event partitions expire after 400 days.[^bq-manage-partitioned] Tables in `sandbox` expire after 7 days through the dataset's default table expiration.\n\n## 4. Scan Guardrails\n\n- **R5.** Scheduled queries and dashboard connections set a maximum bytes billed value. A query that would read more than the limit fails and does not run.\n- **R6.** The project sets a daily query usage quota at project level and a second one per user.[^bq-custom-quotas]\n- **R7.** A pruning check runs weekly. It reads `INFORMATION_SCHEMA.JOBS` for the last 7 days, finds the queries that referenced `analytics.events`, and lists the jobs with the highest bytes processed together with the submitting user. The view keeps job history for 180 days, so the same check can also produce a trend line.[^bq-jobs-view]\n\n## 5. Access Control\n\n- **R8.** Access is granted to groups at dataset level, never to individuals at table level. Analysts get read access to `analytics`. Only pipeline service accounts can write.\n- **R9.** Columns that identify a person (`user_id`, `ip_address`, `email`) carry policy tags. Only members of the privacy-reviewed group can read them. Everyone else can still query the remaining columns.[^bq-column-security]\n- **R10.** Tenant-facing reports read through row-level access policies that filter on `tenant_id`.[^bq-row-security]\n- **R11.** Pipelines authenticate with the service identity attached to their runtime. Service account keys are not issued for warehouse access.\n\n## 6. Attribution\n\n- **R12.** Datasets and query jobs carry `team`, `env`, and `data_domain` labels, so usage in the job history can be grouped by owner.\n\n## 7. Open Items\n\n1. Should the pruning check fail a deployment when a new scheduled query scans more than an agreed number of partitions, or should it only report?\n2. Does `sandbox` need the partition filter rule, given its 7-day expiry?\n3. Who owns the policy tag taxonomy once the privacy review group is formed?", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 115.05, "y": -283.97, "z": -213.4}, {"id": "raw/event-analytics-design-brief.md", "label": "Event Analytics Platform Design Brief", "baseName": "event-analytics-design-brief", "group": "raw", "color": "#5F6368", "badge": "Raw", "type": "raw-source", "status": "stable", "updated": "", "tags": ["raw/design-brief", "gcp/architecture", "architecture/event-driven"], "aliases": [], "inDegree": 3, "outDegree": 0, "degree": 3, "pagerank": 0.0665, "isOrphan": false, "excerpt": "Illustrative sample source for the starter vault. The platform, the team names, and every figure are fictional. They exist only to give the compiled wiki notes something concrete to cite. Field Value : : Document type Design brief, pre implementation Authoring...", "markdown": "# Event Analytics Platform Design Brief\n\n\u003e Illustrative sample source for the starter vault. The platform, the team names, and every figure are fictional. They exist only to give the compiled wiki notes something concrete to cite.\n\n| Field | Value |\n| :--- | :--- |\n| Document type | Design brief, pre-implementation |\n| Authoring team | Cloud platform team |\n| Review state | Accepted for build |\n| Scope | Ingestion, delivery, enrichment, and analytical storage for product events |\n\n## 1. Context\n\nProduct teams emit page-view, cart, and order events from web and mobile clients. Today a nightly batch job copies those events into the warehouse, so dashboards run a day behind and each load appends to one large unpartitioned table. Analysts filter almost every query by date and tenant, yet each query reads the whole table.\n\nThis brief proposes a streaming path that makes an event queryable within a minute of arrival, and a storage layout where the data a query reads is proportional to the time range it asks for.\n\n## 2. Goals\n\n| ID | Goal | Target |\n| :--- | :--- | :--- |\n| G1 | Freshness | 95th percentile under 60 seconds from an accepted HTTP request to a queryable row |\n| G2 | Durability | No event lost once the ingest API has returned a success status |\n| G3 | Burst tolerance | Sustain 5,000 events per second and absorb 10x bursts lasting up to 15 minutes |\n| G4 | Bounded duplicates | At-least-once delivery end to end, with duplicates removable by `event_id` |\n| G5 | Keyless identity | No exported service account keys anywhere on the path |\n| G6 | Traceability | One trace from the client request through to the warehouse write |\n\nNon-goals: sub-second analytics, multi-region active-active serving, and replacing the transactional order database.\n\n## 3. Proposed Architecture\n\n`​``mermaid\nflowchart LR\n  Clients[\"Web and mobile clients\"] --\u003e Ingest[\"Ingest API (Cloud Run)\"]\n  Ingest --\u003e Topic[(\"Pub/Sub topic events-raw\")]\n  Topic --\u003e|push| Loader[\"Loader (Cloud Run)\"]\n  Topic --\u003e|pull| Sessionizer[\"Sessionizer (GKE Autopilot)\"]\n  Loader --\u003e Events[(\"BigQuery analytics.events\")]\n  Sessionizer --\u003e Sessions[(\"BigQuery analytics.sessions\")]\n  Loader --\u003e Ledger[(\"Cloud SQL processed_events\")]\n  Topic -.-\u003e|5 failed deliveries| DeadLetter[(\"Dead-letter topic\")]\n`​``\n\n### 3.1 Ingest API on Cloud Run\n\nA stateless HTTP service, `events-ingest`, validates each payload against the registered event schema, assigns an `event_id` when the client did not send one, and publishes the message to the `events-raw` topic. It returns a success status only after Pub/Sub has acknowledged the publish call. That ordering is what makes G2 hold. Pub/Sub decouples the service that produces a message from the services that process it,[^pubsub-overview] so once a publish is acknowledged the event no longer depends on the ingest instance staying alive.\n\nThe service scales on request concurrency. Two instances stay warm during business hours to keep cold starts out of the freshness target, and the service scales to zero overnight.\n\n### 3.2 Delivery through Pub/Sub\n\nOne topic feeds two subscriptions:\n\n- `loader-push` is a push subscription. Pub/Sub delivers each message as an HTTP request to the loader and authenticates that request, so the loader can stay private and reject unauthenticated traffic.[^run-pubsub-tutorial]\n- `sessionizer-pull` is a pull subscription with message ordering enabled. The ingest API sets the ordering key to the session ID so that the events of one session arrive in the order they were published.[^pubsub-ordering]\n\nBoth subscriptions forward a message to the `events-dead-letter` topic after five failed delivery attempts, so a single malformed event can neither block the stream nor retry forever.[^pubsub-dead-letter] A separate subscription on the dead-letter topic keeps those messages for inspection and replay.\n\n### 3.3 Loader on Cloud Run\n\nThe loader converts each pushed message into a row and appends it to `analytics.events` through the BigQuery Storage Write API. It answers with a success status only after the append succeeds. Any other response makes Pub/Sub deliver the message again.\n\nBecause delivery is at-least-once, the loader treats `event_id` as an idempotency key and keeps a `processed_events` ledger in Cloud SQL for PostgreSQL with a primary key on `event_id`. For every delivery it:\n\n1. Looks up the `event_id` in the ledger. If the ID is present, it acknowledges the message and stops.\n2. Appends the row to BigQuery.\n3. Inserts the `event_id` into the ledger.\n4. Returns a success status, which acknowledges the message.\n\nA crash between steps 2 and 3 can still produce a duplicate row. The team accepts that window. Consumers that need exact counts read through a view that keeps one row per `event_id`.\n\n### 3.4 Sessionizer on GKE Autopilot\n\nThe sessionizer groups events into sessions that close after 30 minutes of inactivity and writes one row per closed session to `analytics.sessions`. It holds open sessions in memory, keeps a long-lived streaming pull connection, and scales on subscription backlog instead of HTTP request rate. Those three properties fit a Kubernetes Deployment better than a request-driven service, so it runs on a GKE Autopilot cluster.\n\n### 3.5 Analytical Storage in BigQuery\n\n`analytics.events` is partitioned by day on `event_ts` and clustered by `tenant_id`, then `event_type`. Queries must filter on the partitioning column, and partitions expire after 400 days. A query that filters on a date range then reads only the matching partitions and skips the rest of the table.[^bq-partitioned-tables]\n\n### 3.6 Identity\n\nEvery service runs as its own service account and holds only the roles it needs. The ingest API can publish to one topic. The loader can append to one dataset and connect to one database. No service account keys are created:\n\n- Cloud Run services use the service identity attached to the service.\n- Pods on GKE use Workload Identity Federation for GKE.\n- The loader signs in to PostgreSQL with IAM database authentication.\n- The deployment pipeline exchanges its own OIDC token for short-lived Google Cloud credentials through Workload Identity Federation.[^iam-wif]\n\n### 3.7 Rollout\n\nEach Cloud Run deployment creates a new revision that receives no traffic at first. Traffic then moves in four steps (5, 25, 50, and 100 percent) with a 15-minute hold at each step. If the error rate or the 95th percentile latency of the new revision breaches its objective during a hold, all traffic returns to the previous revision.[^run-rollouts]\n\n### 3.8 Observability\n\nAll three services are instrumented with OpenTelemetry and export spans to Cloud Trace. The ingest API starts a trace for every request and copies the W3C trace context into the Pub/Sub message attributes. The loader and the sessionizer continue that trace when they process the message, so a single trace shows the HTTP request, the publish, the delivery, and the warehouse write.\n\n## 4. Runtime Decision\n\n| Component | Runtime | Deciding factors |\n| :--- | :--- | :--- |\n| Ingest API | Cloud Run | Stateless, request-driven, bursty, benefits from scaling to zero |\n| Loader | Cloud Run | Stateless, one push request per message, scales with delivery rate |\n| Sessionizer | GKE Autopilot | In-memory state, streaming pull, backlog-based autoscaling |\n\nThe rule the team adopted: start on Cloud Run, and move a component to GKE Autopilot only when it needs something Cloud Run does not offer for that workload shape.\n\n## 5. Risks and Open Questions\n\n1. **Connection pressure on PostgreSQL.** A burst can add many loader instances at once, and each one holds database connections. The loader caps its maximum instance count and uses a small connection pool per instance.\n2. **Hot ordering keys.** Publish throughput per ordering key is limited, so one runaway session could lag behind. Session IDs should spread load evenly, but this needs a load test.\n3. **Exactly-once delivery.** Pub/Sub offers exactly-once delivery on pull subscriptions. The team will evaluate whether enabling it for the sessionizer removes the need for application-level deduplication there.\n4. **BigQuery subscription.** A subscription that writes straight to a BigQuery table could replace the loader for the raw table. It was set aside for now because the loader also validates and reshapes payloads.\n5. **Cloud Run worker pools.** Cloud Run also has a worker pool resource type for pull-based background work.[^run-overview] It was not evaluated for this brief. If it meets the sessionizer's state and scaling needs, the runtime decision in section 4 should be revisited.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -78.42, "y": -373.23, "z": -131.73}, {"id": "wiki/index.md", "label": "Wiki Index", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 6, "outDegree": 6, "degree": 12, "pagerank": 0.0852, "isOrphan": false, "excerpt": "Compiled knowledge directory for this OKF v0.3 bundle (see Master Index). Core Concepts: 7 notes in . Entities: 5 notes in . Architectural Patterns: 4 notes in . Source Summaries: 2 notes in . Synthesis: 3 notes in .", "markdown": "# Wiki Index\n\nCompiled knowledge directory for this OKF v0.3 bundle (see [Master Index](../index.md)).\n\n## Sections\n\n- [Core Concepts](concepts/index.md): 7 notes in `wiki/concepts/`.\n- [Entities](entities/index.md): 5 notes in `wiki/entities/`.\n- [Architectural Patterns](patterns/index.md): 4 notes in `wiki/patterns/`.\n- [Source Summaries](sources/index.md): 2 notes in `wiki/sources/`.\n- [Synthesis](synthesis/index.md): 3 notes in `wiki/synthesis/`.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 131.54, "y": -39.6, "z": -46.6}, {"id": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "label": "Idempotent Event Consumer and Dead-Letter Queue", "baseName": "Idempotent Event Consumer and Dead-Letter Queue", "group": "pattern", "color": "#FBBC04", "badge": "Pattern", "type": "pattern", "status": "stable", "updated": "", "tags": ["gcp/messaging", "pattern/reliability", "architecture/event-driven"], "aliases": [], "inDegree": 14, "outDegree": 10, "degree": 24, "pagerank": 0.6821, "isOrphan": false, "excerpt": "An idempotent consumer records a deduplication key together with the effect of a message, so a redelivered message changes nothing. A dead letter topic takes messages that keep failing out of the main subscription, so one bad payload cannot stall the backlog. ...", "markdown": "# Idempotent Event Consumer and Dead-Letter Queue\n\nAn **idempotent consumer** records a deduplication key together with the effect of a message, so a redelivered message changes nothing. A **dead-letter topic** takes messages that keep failing out of the main subscription, so one bad payload cannot stall the backlog. Together they make at-least-once delivery from [Pub/Sub](../entities/Cloud%20PubSub.md) safe to land in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](../entities/BigQuery.md).\n\n## Problem\n\n- **Redelivery is normal**: Pub/Sub offers at-least-once delivery by default. A message is redelivered when it is not acknowledged before its deadline, and in rare cases even after an acknowledgment succeeded.[^pubsub-subscriptions]\n- **Exactly-once delivery has a narrow scope**: It is available only on pull subscriptions and only within a single region. Push and export subscriptions do not support it, and a publisher that retries can still create several messages with different message IDs for one logical event.[^pubsub-exactly-once]\n- **Poison messages block healthy ones**: A message that can never be processed is retried until it expires, which consumes consumer capacity and hides the real backlog.[^pubsub-dead-letter]\n\n## Solution\n\n`​``mermaid\nflowchart TD\n  Topic[Events topic] --\u003e Sub[Subscription with retry policy]\n  Sub --\u003e Consumer[Idempotent consumer]\n  Sub -.-\u003e|Delivery attempts exhausted| DLT[Dead-letter topic]\n  Consumer --\u003e Check{Event ID already recorded?}\n  Check --\u003e|No| Write[Apply effect and record event ID]\n  Check --\u003e|Yes| Skip[Skip the effect]\n  Write --\u003e Ack[Acknowledge]\n  Skip --\u003e Ack\n  DLT --\u003e Triage[Triage subscription and replay tool]\n`​``\n\nThree rules hold the pattern together:\n\n- **Key on the event, not the delivery**: The producer assigns an `event_id` once, before the first publish attempt, and sends it with the message. The Pub/Sub message ID is not a safe key, because publisher retries can produce more than one ID for the same event.[^pubsub-exactly-once]\n- **Make it durable, then acknowledge**: The consumer acknowledges only after both the effect and the key are stored. A crash before the acknowledgment causes a redelivery, which the key check absorbs.\n- **Bound the retries**: The subscription uses exponential backoff and forwards a message to a dead-letter topic after a fixed number of delivery attempts.[^pubsub-retry-policy][^pubsub-dead-letter]\n\n## Sink Recipes\n\n| Sink | Deduplication mechanism | Remaining gap |\n| :--- | :--- | :--- |\n| [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), effect and key in one database | A unique constraint on `event_id`, written in the same transaction as the business change with `INSERT ... ON CONFLICT DO NOTHING` | None. The transaction commits both or neither. |\n| [BigQuery](../entities/BigQuery.md) append guarded by a [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) ledger | Look up `event_id` in the ledger, append the row, insert the key, then acknowledge | A crash between the append and the insert can leave a duplicate row, which readers remove by `event_id`. |\n| [BigQuery](../entities/BigQuery.md) through a committed Storage Write API stream | Row offsets give exactly-once appends within the stream. The default stream is at-least-once.[^bq-storage-write-api] | A replay through a different stream is not detected, so `event_id` stays in the table. |\n| [BigQuery](../entities/BigQuery.md) through a BigQuery subscription | Pub/Sub writes rows without consumer code and without exactly-once delivery, so readers deduplicate on `event_id`.[^pubsub-exactly-once] | A row that cannot be written is negatively acknowledged and can be forwarded to a dead-letter topic with an error attribute.[^pubsub-bigquery-subscriptions] |\n\nThe second row is the loader design in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md): a `processed_events` ledger with a primary key on `event_id`, and a deduplicating view for readers that need exact counts.\n\nWhen the effect and the key live in the same [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) database, one transaction covers both:\n\n`​``sql\nBEGIN;\n\nINSERT INTO processed_events (event_id, received_at)\nVALUES (:event_id, now())\nON CONFLICT (event_id) DO NOTHING;\n\n-- Run the business change only when the insert above affected one row.\nUPDATE tenant_usage\nSET event_count = event_count + 1\nWHERE tenant_id = :tenant_id;\n\nCOMMIT;\n`​``\n\nRead-time deduplication in [BigQuery](../entities/BigQuery.md) keeps one row per key. The partition filter comes before the window function, so the query still satisfies [Partition Filter Enforcement Guardrail](Partition%20Filter%20Enforcement%20Guardrail.md):\n\n`​``sql\nSELECT *\nFROM analytics.events\nWHERE event_ts \u003e= TIMESTAMP_SUB(CURRENT_TIMESTAMP(), INTERVAL 1 DAY)\nQUALIFY ROW_NUMBER() OVER (PARTITION BY event_id ORDER BY event_ts) = 1;\n`​``\n\n## Dead-Letter Configuration\n\n- **Attach it to the subscription**: A dead-letter topic is a subscription property, with a maximum number of delivery attempts between 5 and 100.[^pubsub-dead-letter]\n- **Grant the forwarding roles**: The Pub/Sub service account needs permission to publish to the dead-letter topic and to acknowledge on the source subscription. Delivery attempts are counted only when these permissions are in place.[^pubsub-dead-letter]\n- **Give the dead-letter topic its own subscription**: A separate subscription receives the forwarded messages for analysis and replay.[^pubsub-dead-letter]\n- **Expect an approximate count**: Forwarding is best effort, so a message can arrive a few more times than the configured maximum. The idempotency key covers that gap.[^pubsub-dead-letter]\n- **Back off between attempts**: Subscriptions redeliver immediately by default. An exponential backoff policy, with delays between 0 and 600 seconds, gives a failing dependency time to recover.[^pubsub-retry-policy]\n- **Use the forwarding attributes**: Forwarded messages carry `CloudPubSubDeadLetterSourceSubscription` and `CloudPubSubDeadLetterSourceDeliveryCount`, which a replay tool can use to route messages back.[^pubsub-dead-letter]\n\nThe push subscription from the design brief, with five delivery attempts before forwarding:\n\n`​``bash\ngcloud pubsub subscriptions create loader-push \\\n  --topic=events-raw \\\n  --push-endpoint=LOADER_URL \\\n  --push-auth-service-account=PUSH_INVOKER_SERVICE_ACCOUNT \\\n  --ack-deadline=60 \\\n  --min-retry-delay=10s \\\n  --max-retry-delay=600s \\\n  --dead-letter-topic=events-dead-letter \\\n  --max-delivery-attempts=5\n`​``\n\n## Operational Signals\n\n- **Backlog age**: Alert on `subscription/oldest_unacked_message_age_by_region` to catch a consumer that is falling behind.[^pubsub-monitoring]\n- **Dead-letter volume**: Alert when `subscription/dead_letter_message_count` rises above zero.[^pubsub-monitoring]\n- **Duplicates absorbed**: Count skipped effects in the consumer. A sudden rise usually means the acknowledgment deadline is shorter than the processing time.\n- **Trace continuity**: Carry trace context in message attributes so a dead-lettered message can be tied back to the request that produced it, as described in [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Trade-offs\n\n- **Key storage grows**: Prune ledger rows once they are older than the longest window in which a message could still be redelivered or replayed.\n- **Ordering multiplies duplicates**: On a subscription with ordering keys, redelivering one message also redelivers every later message for that key, even acknowledged ones.[^pubsub-ordering] An ordered consumer needs the key check more, not less.\n- **External side effects are not covered**: An email or a call to another API is outside the stored effect. Pass `event_id` to the downstream service as its idempotency token.\n- **A ledger adds a dependency**: Every delivery now needs the database. Cap consumer instances and pool connections so a burst of deliveries does not exhaust [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).\n\n## Related Notes\n\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery modes this pattern builds on.\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) is the source of the loader, ledger, and dead-letter settings used as examples here.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) relies on idempotent handlers so work retried during a rollback is safe.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) turns this pattern into a launch gate.\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md) shows where the consumer sits in the end-to-end flow.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 128.63, "y": 88.16, "z": -32.1}, {"id": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "label": "OpenTelemetry Trace Propagation Across Services", "baseName": "OpenTelemetry Trace Propagation Across Services", "group": "pattern", "color": "#FBBC04", "badge": "Pattern", "type": "pattern", "status": "stable", "updated": "", "tags": ["gcp/observability", "pattern/distributed-tracing", "opentelemetry/context-propagation"], "aliases": [], "inDegree": 13, "outDegree": 9, "degree": 22, "pagerank": 0.5792, "isOrphan": false, "excerpt": "OpenTelemetry is a vendor neutral framework for generating and exporting traces, metrics, and logs.[^otel docs] This pattern uses it to carry one W3C context from the first HTTP request through Cloud Run, across Pub/Sub, and into Cloud SQL for PostgreSQL, so C...", "markdown": "# OpenTelemetry Trace Propagation Across Services\n\nOpenTelemetry is a vendor-neutral framework for generating and exporting traces, metrics, and logs.[^otel-docs] This pattern uses it to carry one W3C `traceparent` context from the first HTTP request through [Cloud Run](../entities/Cloud%20Run.md), across [Pub/Sub](../entities/Cloud%20PubSub.md), and into [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), so Cloud Trace can show the whole path of an event as one trace.[^cloud-trace-docs]\n\n## Problem\n\n- **Each hop keeps its own telemetry**: Without a shared trace ID, latency and errors cannot be attributed across service boundaries.\n- **Asynchronous hops lose context**: HTTP instrumentation forwards headers automatically. A message broker and a database do not, unless the design carries the context for them.\n- **Partial traces mislead**: A trace that ends at the publish call suggests the request finished, while the consumer may still be retrying.\n\n## The Context\n\nThe `traceparent` header has four fields: a version, a 32-character trace ID, a 16-character parent span ID, and trace flags in which `01` means the parent sampled the span.[^cloud-trace-context]\n\n`​``text\ntraceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01\n`​``\n\nOpenTelemetry's default propagator reads and writes this header.[^otel-context-propagation] Google Cloud services that propagate trace context typically accept both `traceparent` and the older `X-Cloud-Trace-Context` header. New code should send `traceparent` and treat the older header as a fallback.[^cloud-trace-context]\n\n## Hop-by-Hop Design\n\n`​``mermaid\nsequenceDiagram\n  participant Client as Client\n  participant Run as Cloud Run API\n  participant Topic as Pub/Sub topic\n  participant Worker as Consumer\n  participant SQL as Cloud SQL\n  participant Trace as Cloud Trace\n  Client-\u003e\u003eRun: HTTP request with traceparent\n  Run-\u003e\u003eTopic: Publish with context attribute\n  Topic-\u003e\u003eWorker: Deliver message\n  Note over Worker: Extract context, start process span\n  Worker-\u003e\u003eSQL: Query with traceparent comment\n  Run--\u003e\u003eTrace: Export spans\n  Worker--\u003e\u003eTrace: Export spans\n  SQL--\u003e\u003eTrace: Send query plan trace\n`​``\n\n| Hop | Carrier | Design rule |\n| :--- | :--- | :--- |\n| Client to [Cloud Run](../entities/Cloud%20Run.md) | HTTP `traceparent` header | Server instrumentation extracts the context and starts a server span. Cloud Run also records its own request spans, sampled at no more than 0.1 requests per second for each instance.[^run-tracing] |\n| [Cloud Run](../entities/Cloud%20Run.md) to [Pub/Sub](../entities/Cloud%20PubSub.md) | Message attribute | The publisher injects the context into a message attribute. Pub/Sub client libraries do this when tracing is enabled, using an attribute with the `googclient_` prefix.[^pubsub-otel-tracing] |\n| [Pub/Sub](../entities/Cloud%20PubSub.md) to consumer | Message attribute | The consumer extracts the creation context and starts a process span that links to it.[^otel-messaging-spans] |\n| Consumer to [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Client span and SQL comment | Database instrumentation starts a client span. Sqlcommenter adds `traceparent` to the statement as a comment, and query insights can then show the query inside the application trace.[^sql-query-insights] |\n| Every hop to logs | Structured log fields | Each service writes the trace and span identifiers into its log entries so they are linked to the trace.[^trace-log-link] |\n\n## Parent or Link Across the Queue\n\nThe messaging conventions use span links as the default way to correlate producers and consumers. A span can have only one parent, so links are the only structure that also works for batches and for several consumers of one message. When a handler processes a single message, the process span may instead use the creation context as its parent, which gives one continuous trace.[^otel-messaging-spans]\n\n- **Single-message handlers**: Use the creation context as the parent. The trace reads top to bottom from the HTTP request to the database write.\n- **Batch consumers**: Start one span for the batch and add a link for each message.\n- **Redeliveries**: Each delivery attempt starts a new process span tied to the same creation context. Retries and dead-lettering in [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) then appear as repeated spans instead of disappearing.\n\n## Sampling\n\n- **Decide once, at the edge**: Head sampling makes the decision as early as possible, without inspecting the whole trace.[^otel-sampling] Downstream services should follow the sampled flag they receive, so a trace is either complete or absent.\n- **Do not rely on platform spans alone**: Because Cloud Run limits the rate of the request spans it records, application-side sampling is what determines coverage for high-volume services.[^run-tracing]\n- **Keep errors visible**: Head sampling cannot guarantee that every failing trace is kept. Use tail sampling in a collector where that matters.[^otel-sampling]\n\n## Implementation Notes\n\n- **One propagator everywhere**: Configure W3C trace context in every service. Mixed propagators break the chain at the first boundary.\n- **Keyless export**: Exporters authenticate with the identity attached to the workload, which needs the Cloud Trace agent role.[^pubsub-otel-tracing] No key file is involved, in line with [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Name the revision**: Add the service name and the Cloud Run revision as resource attributes so canary traffic can be compared in [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Keep payloads out**: Put identifiers in span attributes, never message bodies, credentials, or personal data.\n- **Test the chain**: Send one synthetic request and confirm that a single trace contains the server span, the publish span, the process span, and the database client span.\n\n## Trade-offs\n\n- **Instrumentation coverage varies**: Sqlcommenter supports specific frameworks and drivers. Statements issued outside them carry no trace comment.[^sql-query-insights]\n- **Long gaps stretch traces**: A message that waits in a backlog makes a parent-child trace very long. Links keep producer and consumer traces separate and still navigable.\n- **Older services need an update**: A service that only understands `X-Cloud-Trace-Context` should be changed to prefer `traceparent`.[^cloud-trace-context]\n\n## Related Notes\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) sets the goal this pattern meets: one trace from the client request to the warehouse write.\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery paths that carry the context.\n- [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) uses the trace to explain retries.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) uses per-revision traces as rollout evidence.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) requires one end-to-end trace before launch.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 302.66, "y": 178.12, "z": 75.33}, {"id": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "label": "Partition Filter Enforcement Guardrail", "baseName": "Partition Filter Enforcement Guardrail", "group": "pattern", "color": "#FBBC04", "badge": "Pattern", "type": "pattern", "status": "stable", "updated": "", "tags": ["gcp/data", "pattern/governance", "bigquery/partitioning"], "aliases": [], "inDegree": 10, "outDegree": 6, "degree": 16, "pagerank": 0.5322, "isOrphan": false, "excerpt": "Setting on a partitioned BigQuery table makes the engine reject any query that has no usable filter on the partitioning column. The guardrail turns a team convention (\"always filter by date\") into a rule that is enforced at query time. Partitioning helps only ...", "markdown": "# Partition Filter Enforcement Guardrail\n\nSetting `require_partition_filter` on a partitioned [BigQuery](../entities/BigQuery.md) table makes the engine reject any query that has no usable filter on the partitioning column. The guardrail turns a team convention (\"always filter by date\") into a rule that is enforced at query time.\n\n## Problem\n\n- **Partitioning helps only when queries use it**: A query without a predicate on the partitioning column reads every partition, however well the table is laid out.\n- **Regressions are silent**: A dashboard, a scheduled query, or an ad hoc exploration can drop the date filter and still return correct results, only slower and over far more data.\n- **Review does not scale**: Code review catches some unfiltered queries in pipelines. It never sees queries typed into a console or generated by a tool.\n\n## Solution\n\nEnable the option when the table is created:[^bq-create-partitioned]\n\n`​``sql\nCREATE TABLE analytics.events\n(\n  event_id   STRING    NOT NULL,\n  event_ts   TIMESTAMP NOT NULL,\n  tenant_id  STRING    NOT NULL,\n  event_type STRING    NOT NULL,\n  session_id STRING,\n  payload    JSON\n)\nPARTITION BY DATE(event_ts)\nCLUSTER BY tenant_id, event_type\nOPTIONS (\n  require_partition_filter = TRUE,\n  partition_expiration_days = 400\n);\n`​``\n\nOr add it to an existing partitioned table:[^bq-manage-partitioned]\n\n`​``sql\nALTER TABLE analytics.events\nSET OPTIONS (require_partition_filter = TRUE);\n`​``\n\nAfter that, a query with no qualifying predicate fails with an error stating that the table cannot be queried without a filter that can be used for partition elimination. The requirement also applies to views and materialized views that reference the table.[^bq-query-partitioned]\n\n## What Counts as a Filter\n\nEvery query must include at least one predicate that references only the partitioning column.[^bq-manage-partitioned] For ingestion-time partitioned tables, the predicate uses the `_PARTITIONTIME` or `_PARTITIONDATE` pseudocolumn.[^bq-query-partitioned]\n\n| Predicate on `analytics.events` | Outcome |\n| :--- | :--- |\n| `WHERE event_ts \u003e= TIMESTAMP('[..]')` | Accepted. Only matching partitions are read. |\n| `WHERE event_ts \u003e= TIMESTAMP('[..]') AND tenant_id = 'tenant-042'` | Accepted. Clustering narrows the read further. |\n| `WHERE tenant_id = 'tenant-042'` | Rejected. No predicate on the partitioning column. |\n| `WHERE event_ts \u003e= TIMESTAMP('[..]') OR tenant_id = 'tenant-042'` | Rejected. The predicate does not reference only the partitioning column. |\n\n## Why It Contradicts the Legacy Layout\n\n[Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) treats a full table scan as the normal access path: there is no partitioning column, so every reader scans the whole history. This guardrail takes the opposite position and makes an unfiltered scan an error. The two cannot be applied to the same table, which is why the relationship is recorded as a contradiction rather than a refinement.\n\nMoving from one to the other is a migration, not a setting. [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records the route taken for the legacy table in this vault:\n\n- **Rebuild the table as partitioned and clustered**, with the option set, following [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md).\n- **Backfill history** into the new table and point writers at it.\n- **Repoint readers through a compatibility view**. Because the requirement also applies to views, each query through the view now has to carry a date filter.\n- **Retire the legacy table** once the row counts of the two tables match.\n\n## Rollout on Existing Tables\n\n- **Inventory**: List base tables that do not yet have the option, using the `TABLE_OPTIONS` view.[^bq-table-options]\n- **Observe**: Find the queries that would start failing, using the job history that [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) already reads.\n- **Enforce**: Apply the `ALTER TABLE` statement table by table, starting with the largest.\n- **Retain**: Add `partition_expiration_days` so old partitions are removed automatically.[^bq-manage-partitioned]\n\n`​``sql\nSELECT\n  t.table_schema,\n  t.table_name\nFROM\n  analytics.INFORMATION_SCHEMA.TABLES AS t\nLEFT JOIN\n  analytics.INFORMATION_SCHEMA.TABLE_OPTIONS AS o\n  ON o.table_schema = t.table_schema\n  AND o.table_name = t.table_name\n  AND o.option_name = 'require_partition_filter'\nWHERE\n  t.table_type = 'BASE TABLE'\n  AND COALESCE(o.option_value, 'false') != 'true'\nORDER BY\n  t.table_name;\n`​``\n\n## Trade-offs\n\n- **A filter is required, a narrow filter is not**: `WHERE event_ts \u003e TIMESTAMP('1970-01-01')` satisfies the rule and still reads everything. Pair the guardrail with [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) to see how much each query actually scans. The governance notes add a second limit for the same reason: scheduled queries and dashboard connections set a maximum bytes billed value, so an over-wide query fails instead of running.\n- **Existing queries break at once**: Turning the option on fails every unfiltered reader immediately. Stage the change and announce it.\n- **Small or short-lived tables may not need it**: Reference tables that are read in full by design can leave the option off. Whether a short-lived sandbox dataset needs the rule is an open item in the governance notes.\n- **Full-history jobs stay possible**: A backfill or training job can pass an explicit wide range. The intent is then visible in the SQL instead of implied by omission.\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) defines the layout this guardrail protects.\n- [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures whether queries prune in practice.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records the rule that every partitioned table in the `analytics` dataset sets this option.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) lists the guardrail as a launch gate.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 332.62, "y": 201.73, "z": 81.16}, {"id": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "label": "Revision Traffic Splitting and Canary Rollback", "baseName": "Revision Traffic Splitting and Canary Rollback", "group": "pattern", "color": "#FBBC04", "badge": "Pattern", "type": "pattern", "status": "stable", "updated": "", "tags": ["gcp/compute", "pattern/release-engineering", "architecture/serverless"], "aliases": [], "inDegree": 10, "outDegree": 9, "degree": 19, "pagerank": 0.4245, "isOrphan": false, "excerpt": "Every deployment to Cloud Run creates a new revision. This pattern releases that revision with no traffic, shifts a small share of requests to it, and moves forward only while health signals stay inside the service level objective. Rolling back is a routing ch...", "markdown": "# Revision Traffic Splitting and Canary Rollback\n\nEvery deployment to [Cloud Run](../entities/Cloud%20Run.md) creates a new revision. This pattern releases that revision with no traffic, shifts a small share of requests to it, and moves forward only while health signals stay inside the service-level objective. Rolling back is a routing change, not a rebuild.\n\n## Problem\n\n- **All-at-once releases expose every user**: A regression that reaches 100 percent of traffic immediately becomes an incident.\n- **Probes prove readiness, not correctness**: Startup, liveness, and readiness probes tell Cloud Run when an instance can start, must restart, or should receive traffic.[^run-health-checks] They do not show whether the new code returns more errors or responds more slowly under real requests.\n- **Slow rollbacks extend incidents**: A rollback that needs a new build and deploy takes minutes that a routing change does not.\n\n## Solution\n\n`​``mermaid\nflowchart TD\n  Deploy[Deploy revision with no traffic] --\u003e Smoke{Smoke test on tag URL passes?}\n  Smoke --\u003e|No| Stop[Stop and fix forward]\n  Smoke --\u003e|Yes| Canary[Shift 5 percent to canary]\n  Canary --\u003e Gate{Error ratio and latency within SLO?}\n  Gate --\u003e|Yes| Promote[Step to 25, 50, then 100 percent]\n  Gate --\u003e|No| Rollback[Route 100 percent to stable revision]\n`​``\n\n- **Deploy dark**: Deploy with `--no-traffic` and a tag. The tag gives the revision its own URL, so it can be tested directly without serving production requests.[^run-rollouts]\n- **Shift a small share**: Assign a low percentage, for example 5 percent, to the tagged revision. Changing the split does not require a redeploy.[^run-rollouts]\n- **Hold at the gate**: Keep the split for a fixed observation window and compare the canary with the stable revision. The rollout in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) holds each step for 15 minutes and watches the error rate and the 95th percentile latency of the new revision.\n- **Promote in steps**: Repeat the gate at each increment until the canary serves all traffic.\n- **Roll back by routing**: Send 100 percent of traffic to the previous revision by name. Requests already in flight are not dropped during the change.[^run-rollouts]\n\n`​``bash\n# 1. Deploy the candidate without traffic and tag it for smoke tests.\ngcloud run deploy events-ingest --image IMAGE_URL --no-traffic --tag canary\n\n# 2. Send 5 percent of requests to the tagged revision.\ngcloud run services update-traffic events-ingest --to-tags canary=5\n\n# 3a. Promote after the gate passes.\ngcloud run services update-traffic events-ingest --to-tags canary=100\n\n# 3b. Or roll back to the last known good revision.\ngcloud run services update-traffic events-ingest --to-revisions STABLE_REVISION=100\n`​``\n\n## Health Gate\n\n| Signal | Where it comes from | Example rollback trigger |\n| :--- | :--- | :--- |\n| Instance readiness | Startup and readiness probes on the revision[^run-health-checks] | The revision never becomes ready, or instances keep leaving rotation |\n| Server error ratio | Request count for the `cloud_run_revision` resource, compared per revision[^run-monitoring] | The canary error ratio exceeds the stable revision by an agreed margin |\n| Latency | Request latencies for the same resource[^run-monitoring] | The canary 95th percentile crosses the objective |\n| Error budget | The service-level objective and its error budget in service monitoring[^slo-monitoring] | The budget is consumed faster than the agreed rate during the rollout |\n| Downstream pressure | Connection counts on [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) and backlog age on [Pub/Sub](../entities/Cloud%20PubSub.md) | Either grows only after the traffic shift |\n\nThe margins and window lengths are team decisions derived from the service's own objective. They are not platform defaults.\n\n## Automating the Gate\n\nCloud Deploy can run the same sequence as a pipeline. Its canary strategy creates one phase per percentage increment plus a final stable phase, lets Cloud Run split traffic between the old and new revisions, and can run a verify job in each phase.[^deploy-canary] Keep the manual commands above documented as the break-glass path.\n\n## Preconditions and Trade-offs\n\n- **Schema changes must be backward compatible**: Both revisions run at the same time against the same [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) database. Add columns first, switch readers and writers, and remove old columns in a later release.\n- **Handlers must be idempotent**: A request or event retried during a rollback may be handled by either revision. [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) makes that safe.\n- **The split is per request**: One user can reach both revisions during a rollout, so responses must stay compatible. Session affinity changes how the split behaves and should be tested on purpose.[^run-rollouts]\n- **Low traffic weakens the signal**: A 5 percent share of a few requests per minute says little. Lengthen the window or drive synthetic requests at the tag URL.\n- **Traces need the revision name**: Record the `K_REVISION` environment variable as a resource attribute so canary spans can be filtered, as described in [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Related Notes\n\n- [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) explains revisions and request-driven scaling.\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) is the source of the four-step rollout used as the example here.\n- [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) compares this rollout model with Kubernetes rolling updates.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) requires a tested rollback before launch.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 108.68, "y": 271.1, "z": 4.6}, {"id": "wiki/patterns/index.md", "label": "Architectural Patterns", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 1, "outDegree": 6, "degree": 7, "pagerank": 0.0188, "isOrphan": false, "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). Idempotent Event Consumer and Dead Letter Queue: Pair a deduplication key with a dead letter topic so at least once Pub/Sub delivery produces exactly one durable effect in Cloud SQL for Postgre...", "markdown": "# Architectural Patterns\n\nOKF v0.3 subdirectory index for `wiki/patterns/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md): Pair a deduplication key with a dead-letter topic so at-least-once Pub/Sub delivery produces exactly one durable effect in Cloud SQL for PostgreSQL or BigQuery.\n- [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md): Carry one W3C traceparent context from the first HTTP request through Cloud Run, across Pub/Sub, and into Cloud SQL for PostgreSQL so a single trace shows the whole path of an event.\n- [Partition Filter Enforcement Guardrail](Partition%20Filter%20Enforcement%20Guardrail.md): Set require_partition_filter on large partitioned BigQuery tables so the engine rejects any query that cannot prune partitions.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md): Release each Cloud Run revision with no traffic, shift requests to it in small steps, and return to the last good revision when health signals leave the service-level objective.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 69.77, "y": 94.21, "z": -101.99}, {"id": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "label": "Cloud Run vs GKE Autopilot Decision Matrix", "baseName": "Cloud Run vs GKE Autopilot Decision Matrix", "group": "synthesis", "color": "#00ACC1", "badge": "Synthesis", "type": "synthesis", "status": "stable", "updated": "", "tags": ["gcp/compute", "synthesis/decision-matrix", "architecture/containers"], "aliases": [], "inDegree": 11, "outDegree": 15, "degree": 26, "pagerank": 0.419, "isOrphan": false, "excerpt": "Cloud Run and Google Kubernetes Engine in Autopilot mode both run the same container image without node management by the team. The decision is how much of the Kubernetes API the workload needs. Cloud Run is best suited to stateless, request driven and event d...", "markdown": "# Cloud Run vs GKE Autopilot Decision Matrix\n\n[Cloud Run](../entities/Cloud%20Run.md) and [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) in Autopilot mode both run the same container image without node management by the team. The decision is how much of the Kubernetes API the workload needs. Cloud Run is best suited to stateless, request-driven and event-driven services, while GKE is best suited to stateful applications, complex microservices, and cases where deep control over Kubernetes is essential.[^gke-and-cloud-run]\n\n## Decision Table\n\n| Criterion | Lean toward [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) | Lean toward [Autopilot](../concepts/GKE%20Autopilot.md) | Related note |\n| :--- | :--- | :--- | :--- |\n| Infrastructure to operate | No cluster to create or manage[^run-overview] | Google manages nodes, while the team stays responsible for the core Kubernetes aspects[^gke-autopilot-overview][^gke-and-cloud-run] | [Autopilot concept](../concepts/GKE%20Autopilot.md) |\n| Workload shape | Stateless services, functions, and jobs that run to completion[^gke-and-cloud-run] | Stateful applications and complex microservices with specific resource needs[^gke-and-cloud-run] | [Reference architecture](Google%20Cloud%20Serverless%20Analytics%20Reference.md) |\n| Kubernetes API | Not needed by the workload | Operators, custom resources, or existing manifests are part of the design | [GKE](../entities/Google%20Kubernetes%20Engine.md) |\n| Scaling | Request-driven, down to zero instances when idle[^run-autoscaling] | Replica counts follow CPU, memory, or custom metrics | [Serverless containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) |\n| Request shape | HTTP, gRPC, or WebSocket requests that finish within the timeout, 5 minutes by default and 60 at most[^run-overview][^run-request-timeout] | Custom TCP or UDP protocols, or work that outlives a request timeout | [Cloud Run](../entities/Cloud%20Run.md) |\n| Event consumption | Push delivery to a service, or a worker pool for always-on pull consumers[^run-overview] | Consumers that also need Kubernetes scheduling, storage, or operators | [Pub/Sub pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) |\n| State | State is kept in [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](../entities/BigQuery.md) | Pods need stable identities or a persistent volume for each replica | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| Rollouts | Built-in revision traffic splitting[^run-rollouts] | Rolling updates, with canaries added through a gateway or delivery pipeline | [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Identity | A service account attached to each service[^run-service-identity] | Kubernetes ServiceAccounts referenced directly in IAM policies[^gke-workload-identity] | [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| Tracing | Not a differentiator: OpenTelemetry spans are exported the same way | Not a differentiator: OpenTelemetry spans are exported the same way | [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n\n## Illustrative Workload Mix\n\nThe chart below is a planning example for a platform team that sorts its container workloads by class. The percentages are illustrative, not measured data. Replace them with your own inventory before using the chart in a review.\n\n`​``mermaid\npie title Illustrative workload mix by class\n  \"Stateless HTTP APIs\" : 40\n  \"Event-driven consumers\" : 20\n  \"Scheduled and batch jobs\" : 15\n  \"Stateful services\" : 15\n  \"Operators and custom agents\" : 10\n`​``\n\n| Workload class | Usual home | Reason |\n| :--- | :--- | :--- |\n| Stateless HTTP APIs | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) service | Request-driven scaling and revision traffic splitting cover the need |\n| Event-driven consumers | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) service or worker pool | Push and pull consumers of [Pub/Sub](../entities/Cloud%20PubSub.md) run without a cluster |\n| Scheduled and batch jobs | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) job | The task runs to completion and then releases its instances |\n| Stateful services | [Autopilot](../concepts/GKE%20Autopilot.md) | Stable pod identity and persistent volumes are Kubernetes features |\n| Operators and custom agents | [Autopilot](../concepts/GKE%20Autopilot.md) | Custom resources and controllers require the Kubernetes API |\n\nIn this example, the first three classes, 75 percent of workloads, lean toward Cloud Run and the remaining 25 percent lean toward Autopilot.\n\n## Applied to the Design Brief\n\n[Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) places three components with the same criteria:\n\n| Component | Runtime | Deciding factors |\n| :--- | :--- | :--- |\n| Ingest API | [Cloud Run](../entities/Cloud%20Run.md) | Stateless, request-driven, and bursty, with scaling to zero overnight |\n| Loader | [Cloud Run](../entities/Cloud%20Run.md) | Stateless, one push request for each message from [Pub/Sub](../entities/Cloud%20PubSub.md) |\n| Sessionizer | [GKE](../entities/Google%20Kubernetes%20Engine.md) in [Autopilot](../concepts/GKE%20Autopilot.md) mode | In-memory session state, a long-lived streaming pull connection, and scaling on backlog |\n\nThe brief leaves one question open: Cloud Run worker pools, which handle always-on pull workloads, were not evaluated for the sessionizer.[^run-overview] If they meet its state and scaling needs, that placement should be revisited.\n\n## Decision Rules\n\n- **Start with the simpler runtime**: Place a new stateless workload on Cloud Run and move it only when it needs something Cloud Run does not offer for that workload shape. The same image runs on both platforms, and the Cloud Run Admin API v1 is designed to be compatible with the Kubernetes API, which keeps a later move small.[^gke-and-cloud-run]\n- **Treat Kubernetes features as hard requirements**: Custom resources, operators, per-replica persistent volumes, and non-HTTP protocols point to Autopilot regardless of team preference.\n- **Use both when the system has both shapes**: Running some workloads on each platform is a supported strategy.[^gke-and-cloud-run] [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md) does exactly that, with ingestion on Cloud Run and stateful processing on Autopilot.\n- **Keep the cross-cutting controls identical**: Identity, tracing, and idempotent event handling should not depend on the runtime. [Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md) applies to both.\n- **Revisit when the shape changes**: A Cloud Run service that has grown always-on instances and several sidecars, or a Deployment that is one stateless container scaled by request load, is a sign the workload sits on the wrong side of the table.\n\n## Related Notes\n\n- [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) and [GKE Autopilot](../concepts/GKE%20Autopilot.md) describe each runtime on its own terms.\n- [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) details the Cloud Run rollout model referenced in the table.\n- [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) covers keyless identity for both runtimes.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -339.79, "y": 147.0, "z": -170.33}, {"id": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "label": "Google Cloud Serverless Analytics Reference", "baseName": "Google Cloud Serverless Analytics Reference", "group": "synthesis", "color": "#00ACC1", "badge": "Synthesis", "type": "synthesis", "status": "stable", "updated": "", "tags": ["gcp/architecture", "synthesis/serverless", "architecture/event-driven"], "aliases": [], "inDegree": 18, "outDegree": 20, "degree": 38, "pagerank": 0.8878, "isOrphan": false, "excerpt": "This synthesis connects stateless ingestion on Cloud Run, asynchronous delivery through Pub/Sub, stateful processing on Google Kubernetes Engine, a deduplication ledger in Cloud SQL for PostgreSQL, and partitioned analytics in BigQuery into one composable refe...", "markdown": "# Google Cloud Serverless Analytics Reference\n\nThis synthesis connects stateless ingestion on [Cloud Run](../entities/Cloud%20Run.md), asynchronous delivery through [Pub/Sub](../entities/Cloud%20PubSub.md), stateful processing on [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md), a deduplication ledger in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), and partitioned analytics in [BigQuery](../entities/BigQuery.md) into one composable reference pattern.[^gcp-arch-center] It generalizes the platform described in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) and the table rules in [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md).\n\n## End-to-End Sequence\n\n`​``mermaid\nsequenceDiagram\n  autonumber\n  participant Client as Client\n  participant Ingest as Cloud Run ingest API\n  participant Topic as Pub/Sub topic\n  participant Loader as Cloud Run loader\n  participant SQL as Cloud SQL ledger\n  participant BQ as BigQuery\n  participant GKE as GKE sessionizer\n  Client-\u003e\u003eIngest: POST /events with traceparent\n  Ingest-\u003e\u003eTopic: Publish with event_id\n  Ingest--\u003e\u003eClient: Success after publish is acknowledged\n  Topic-\u003e\u003eLoader: Push delivery\n  Loader-\u003e\u003eSQL: Look up event_id\n  Loader-\u003e\u003eBQ: Append row to analytics.events\n  Loader-\u003e\u003eSQL: Insert event_id\n  Loader--\u003e\u003eTopic: Success response acknowledges\n  Topic-\u003e\u003eGKE: Streaming pull with ordering keys\n  GKE-\u003e\u003eBQ: Write closed sessions\n  Note over Topic,Loader: Five failed deliveries go to a dead-letter topic\n`​``\n\n## Component Roles\n\n| Layer | Service | Role in the flow | Governing notes |\n| :--- | :--- | :--- | :--- |\n| Ingestion edge | [Cloud Run](../entities/Cloud%20Run.md) | Validates each event, publishes it, and reports success only after the publish is acknowledged | [Serverless containers](../concepts/Cloud%20Run%20Serverless%20Containers.md), [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Event backbone | [Pub/Sub](../entities/Cloud%20PubSub.md) | Buffers events and delivers them at least once to a push and a pull subscription[^pubsub-subscriptions] | [Pub/Sub pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md), [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| Stateless loading | [Cloud Run](../entities/Cloud%20Run.md) | Turns each pushed message into one appended row | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n| Stateful processing | [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) | Holds open sessions in memory and scales on backlog, on Autopilot | [GKE Autopilot](../concepts/GKE%20Autopilot.md), [Decision matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) |\n| Deduplication ledger | [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Records each processed `event_id` under a primary key | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| Analytics | [BigQuery](../entities/BigQuery.md) | Stores events in a table partitioned by day and clustered by tenant and event type[^bq-partitioned-tables] | [Partitioning and clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [Filter guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) |\n\n## Design Decisions\n\n- **Success means published**: The ingestion service validates, publishes, and only then answers the client. Slow or failing downstream work never holds a client connection open, and an accepted event no longer depends on the ingest instance.\n- **One topic, two delivery modes**: A push subscription drives the stateless loader, and a pull subscription with ordering keys feeds the stateful consumer. [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) explains the choice.\n- **Each workload on the runtime that fits it**: Stateless, request-driven services suit Cloud Run. Stateful applications and workloads that need deep control over Kubernetes suit GKE.[^gke-and-cloud-run] [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) gives the criteria.\n- **Idempotency instead of exactly-once**: Delivery is at least once, so the loader follows [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) and the events table keeps `event_id` for read-time deduplication.\n- **No stored credentials**: Cloud Run services use their attached identity, GKE pods use Workload Identity Federation for GKE, and the loader signs in to PostgreSQL with IAM database authentication. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Partitioned by default**: Event tables follow [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), and [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) rejects queries that cannot prune. This replaces the layout recorded in [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md).\n- **One trace per event**: The `traceparent` context travels in message attributes from the HTTP request to the warehouse write, following [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Alternative Considered\n\nA BigQuery subscription can write messages straight to a table with no consumer code.[^pubsub-bigquery-subscriptions] The design brief set it aside because its loader also validates and reshapes payloads. It remains the simpler choice when messages can land unchanged.\n\n## Architectural Composition\n\n- **Stateless edge and ingestion**: Deploy bursty HTTP APIs and webhook receivers on [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) so capacity follows demand, and release them with [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Asynchronous backbone**: Use the delivery modes in [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) to separate ingestion from processing and to absorb bursts.\n- **Stateful and operator-driven services**: Run long-lived Kubernetes workloads, custom controllers, and multi-container pods on [GKE Autopilot](../concepts/GKE%20Autopilot.md).\n- **Analytical storage layout**: Land telemetry in tables configured with [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) and validate scan efficiency with [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md).\n\n## Operating the Reference\n\n[Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md) turns the decisions above into launch gates: keyless identity, an end-to-end trace, a tested rollback, duplicate-safe consumers, and bounded analytical scans.\n\n## Source Context\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) supplies the components, targets, and runtime decisions.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) supplies the table layout, scan, and access rules.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -64.47, "y": 211.36, "z": -180.5}, {"id": "wiki/synthesis/Production Readiness and Observability Checklist.md", "label": "Production Readiness and Observability Checklist", "baseName": "Production Readiness and Observability Checklist", "group": "synthesis", "color": "#00ACC1", "badge": "Synthesis", "type": "synthesis", "status": "stable", "updated": "", "tags": ["gcp/operations", "synthesis/production-readiness", "architecture/observability"], "aliases": [], "inDegree": 18, "outDegree": 15, "degree": 33, "pagerank": 0.9449, "isOrphan": false, "excerpt": "This checklist is the launch gate for Google Cloud Serverless Analytics Reference. It unites five controls that are each defined in their own note, and asks for one piece of verifiable evidence per control. The selection follows the operational excellence and ...", "markdown": "# Production Readiness and Observability Checklist\n\nThis checklist is the launch gate for [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md). It unites five controls that are each defined in their own note, and asks for one piece of verifiable evidence per control. The selection follows the operational excellence and reliability pillars of the Well-Architected Framework: define objectives, monitor comprehensively, manage change, and recover automatically.[^waf-operational-excellence][^waf-reliability]\n\n## Gate Order\n\n`​``mermaid\nflowchart LR\n  Identity[Keyless identity] --\u003e Trace[End-to-end trace]\n  Trace --\u003e Rollout[Safe rollout]\n  Rollout --\u003e Consumer[Duplicate-safe consumers]\n  Consumer --\u003e Scans[Bounded analytical scans]\n  Scans --\u003e Launch([Production launch])\n`​``\n\nThe order is deliberate. Telemetry export and database access depend on identity, the rollout gate needs traces as evidence, and the consumer and scan gates are verified by replaying traffic through a release that can be rolled back.\n\n## Launch Gates\n\n| Gate | Control | Pass criteria | Evidence | Owning note |\n| :--- | :--- | :--- | :--- | :--- |\n| 1 | Keyless identity | No user-managed service account keys exist. Workloads use attached or federated identities, and database logins use IAM authentication.[^iam-wif][^sql-iam-auth] | Empty key inventory and reviewed IAM bindings | [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| 2 | End-to-end trace | One synthetic event produces a single trace in Cloud Trace that covers the HTTP request, the publish, the consumer, and the SQL statement.[^cloud-trace-docs] | Link to the trace | [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n| 3 | Safe rollout | New revisions start with no traffic and pass a canary gate with a fixed hold at each step, and the rollback command has been exercised. | Record of the last rollback drill | [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| 4 | Duplicate-safe consumers | Delivering the same event twice produces one durable effect. The dead-letter topic has a subscription and an alert.[^pubsub-monitoring] | Replay test result and alert policy | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| 5 | Bounded analytical scans | Event tables require a partition filter, scheduled queries set a scan limit, and recent job history shows no unexpected full scans.[^bq-jobs-view] | Output of the attested computation | [Pruning check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) |\n\n## Signals to Alert On\n\n| Signal | Source | What it protects |\n| :--- | :--- | :--- |\n| Error budget consumption | Service-level objective on the [Cloud Run](../entities/Cloud%20Run.md) service[^slo-monitoring] | Stops a rollout before users notice |\n| Oldest unacknowledged message age | Regional backlog metric on the [Pub/Sub](../entities/Cloud%20PubSub.md) subscription[^pubsub-monitoring] | Shows a consumer that is falling behind |\n| Dead-letter message count | Forwarding metric on the same subscription[^pubsub-monitoring] | Surfaces poison messages |\n| Connection saturation | Database metrics for [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Catches a consumer or canary that exhausts connections |\n| Bytes processed per query | Job history in [BigQuery](../entities/BigQuery.md)[^bq-jobs-view] | Detects pruning regressions on event tables |\n\n## What the Controls Share\n\n- **Identity comes first**: Trace exporters, publishers, and database clients all authenticate as the workload. When identity is misconfigured the first symptom is often missing telemetry, which looks like an observability fault. Closing [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) first removes that ambiguity.\n- **Idempotency makes rollback safe**: A rollback replays work that was in flight. Without the deduplication keys from [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) would trade one incident for another.\n- **Tracing is the evidence for the other gates**: The revision attribute shows which revision handled a request, repeated process spans show retries, and the SQL comment ties a slow statement to its request. [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) is therefore a dependency of the rollout and consumer gates, not an optional extra.\n- **Prevention and measurement are different controls**: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) blocks unfiltered queries at query time, while [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures what queries actually scanned. The gate asks for both because a required filter can still be too wide.\n\n## Review Cadence\n\n- **Before the first launch**: Pass all five gates and record the evidence.\n- **Every release**: Run gates 2 and 3 in the delivery pipeline.\n- **Weekly**: Run [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) over the last 7 days of jobs, as the governance notes require, and review the dead-letter subscription.\n- **After an incident**: Add the signal that would have caught it, then update this note.\n\n## Source Context\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) states the targets behind gates 1 to 4: no exported keys, one trace for each event, a staged rollout, and duplicates removable by `event_id`.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) states the rules behind gate 5 and leaves open whether the pruning check should block a deployment or only report.\n\n## Related Notes\n\n- [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md) is the architecture these gates protect.\n- [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) explains why the gates do not depend on the runtime.\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery behavior behind gate 4.\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) is the preventive half of gate 5.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -311.42, "y": 75.08, "z": -53.86}, {"id": "wiki/synthesis/index.md", "label": "Synthesis", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 1, "outDegree": 5, "degree": 6, "pagerank": 0.0188, "isOrphan": false, "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). Cloud Run vs GKE Autopilot Decision Matrix: Criteria for placing a containerized workload on Cloud Run or GKE Autopilot, with a decision table and an illustrative workload mix. Google Cloud Ser...", "markdown": "# Synthesis\n\nOKF v0.3 subdirectory index for `wiki/synthesis/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md): Criteria for placing a containerized workload on Cloud Run or GKE Autopilot, with a decision table and an illustrative workload mix.\n- [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md): Reference architecture combining Cloud Run ingestion and loading, Pub/Sub delivery, a stateful GKE Autopilot consumer, a Cloud SQL for PostgreSQL deduplication ledger, and partitioned BigQuery analytics.\n- [Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md): Five launch gates for the serverless analytics reference: keyless identity, end-to-end tracing, safe rollout, duplicate-safe consumers, and bounded analytical scans.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -128.29, "y": 126.56, "z": -70.39}, {"id": "wiki/concepts/BigQuery Partition Pruning Check.md", "label": "BigQuery Partition Pruning Check", "baseName": "BigQuery Partition Pruning Check", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "Attested Computation", "status": "stable", "updated": "", "tags": ["gcp/data", "okf/attested-computation", "observability/query-audit"], "aliases": [], "inDegree": 9, "outDegree": 7, "degree": 16, "pagerank": 0.4797, "isOrphan": false, "excerpt": "This Attested Computation turns the design rules in BigQuery Partitioning and Clustering into evidence. For each recent single table query against a partitioned table, it compares the bytes the query processed with the logical size of the table it read. A near...", "markdown": "# BigQuery Partition Pruning Check\n\nThis Attested Computation turns the design rules in [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md) into evidence. For each recent single-table query against a partitioned table, it compares the bytes the query processed with the logical size of the table it read. A `scan_ratio` near 1.0 means the query read about as much data as the table holds, so its partition filter, if it had one, pruned almost nothing.[^bq-jobs-view][^bq-table-storage]\n\n## Parameters\n\n| Name | Type | Meaning |\n| :--- | :--- | :--- |\n| `lookback_days` | integer | Trailing window of finished query jobs to audit, counted back from the time of the run. The JOBS view keeps 180 days of history. |\n\nThe weekly check in the [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) corresponds to `lookback_days = 7`; a longer window turns the same output into a trend line.[^bq-jobs-view]\n\n## Receipt and Attestation\n\n- **Executor**: The SQL in the Computation section runs as a BigQuery query job, and the receipt for the run is that job's `job_id` and `total_bytes_billed`.\n- **Attester**: `INFORMATION_SCHEMA.JOBS` records every job in the project, including its query text, final state, and bytes billed. A consumer checks a receipt by looking up its `job_id` in the view and comparing the recorded values. A receipt that does not match is not attested.[^bq-jobs-view]\n- **Permissions**: Reading every user's jobs requires `bigquery.jobs.listAll`, and reading `TABLE_STORAGE` requires table metadata access through `bigquery.tables.get` and `bigquery.tables.list`.[^bq-jobs-view][^bq-table-storage]\n\n## Reading the Results\n\n- **Ratio Near or Above 1.0**: The query read roughly the whole table. Check its filter on the partitioning column first: a filter whose value comes from a subquery, or that mixes in other columns, does not prune.[^bq-query-partitions]\n- **Low Ratio**: Not proof of pruning. BigQuery also reads only the columns a query references, so a narrow query over every partition can still look small. Confirm with the query plan.\n- **Repeat Offenders**: Group the output by `user_email` or `table_path` to find dashboards and scheduled queries that need a constant date filter, then make the filter mandatory with the [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md).\n- **Out of Scope**: Unpartitioned tables such as the [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) never appear, because there is nothing to prune. Neither do queries that join several tables, since their bytes cannot be attributed to one table.\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md)\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n\n# Computation\n\n`​``sql\n-- Rank recent single-table SELECT jobs on partitioned tables by the share of\n-- each table's logical bytes they processed. Replace region-us with the\n-- region that holds your datasets.\nWITH recent_jobs AS (\n  SELECT\n    job_id,\n    user_email,\n    creation_time,\n    total_bytes_processed,\n    total_bytes_billed,\n    referenced_tables[SAFE_OFFSET(0)] AS ref\n  FROM `region-us`.INFORMATION_SCHEMA.JOBS\n  WHERE creation_time \u003e= TIMESTAMP_SUB(CURRENT_TIMESTAMP(), INTERVAL @lookback_days DAY)\n    AND job_type = 'QUERY'\n    AND statement_type = 'SELECT'\n    AND state = 'DONE'\n    AND error_result IS NULL\n    AND cache_hit IS NOT TRUE\n    AND ARRAY_LENGTH(referenced_tables) = 1\n),\npartitioned_tables AS (\n  SELECT\n    project_id,\n    table_schema,\n    table_name,\n    total_partitions,\n    total_logical_bytes\n  FROM `region-us`.INFORMATION_SCHEMA.TABLE_STORAGE\n  WHERE deleted IS NOT TRUE\n    AND total_partitions \u003e 0\n    AND total_logical_bytes \u003e 0\n)\nSELECT\n  j.job_id,\n  j.user_email,\n  j.creation_time,\n  FORMAT('%s.%s.%s', t.project_id, t.table_schema, t.table_name) AS table_path,\n  t.total_partitions,\n  j.total_bytes_processed,\n  j.total_bytes_billed,\n  t.total_logical_bytes,\n  ROUND(SAFE_DIVIDE(j.total_bytes_processed, t.total_logical_bytes), 3) AS scan_ratio\nFROM recent_jobs AS j\nJOIN partitioned_tables AS t\n  ON t.project_id = j.ref.project_id\n  AND t.table_schema = j.ref.dataset_id\n  AND t.table_name = j.ref.table_id\nORDER BY scan_ratio DESC, j.total_bytes_billed DESC\nLIMIT 50;\n`​``", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 40.09, "y": -65.7, "z": -75.46}, {"id": "wiki/concepts/BigQuery Partitioning and Clustering.md", "label": "BigQuery Partitioning and Clustering", "baseName": "BigQuery Partitioning and Clustering", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "stable", "updated": "", "tags": ["gcp/data", "architecture/analytics", "bigquery/storage-layout"], "aliases": [], "inDegree": 10, "outDegree": 8, "degree": 18, "pagerank": 0.5189, "isOrphan": false, "excerpt": "Partitioning divides a BigQuery table into segments by a time unit column, ingestion time, or an integer range. Clustering sorts the storage blocks inside each segment by the values of up to four columns. Together they let BigQuery skip data that a query canno...", "markdown": "# BigQuery Partitioning and Clustering\n\nPartitioning divides a [BigQuery](../entities/BigQuery.md) table into segments by a time-unit column, ingestion time, or an integer range. Clustering sorts the storage blocks inside each segment by the values of up to four columns. Together they let BigQuery skip data that a query cannot need, which cuts bytes processed and latency for the filtered reads that dominate analytical workloads.[^bq-partitioned-tables][^bq-clustered-tables]\n\nThis note **extends** [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md) into the storage tier: the services and jobs described there write the events, and this layout decides how cheaply those events can be read back. It **corroborates** the [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md), because requiring a partition filter only pays off when tables are partitioned on the column that queries actually filter. It also **supersedes** the [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md), the full-scan layout it replaced.\n\n## Design Invariants\n\n- **Partition on Event Time**: Partition append-heavy event tables on the event `TIMESTAMP` or `DATE` column, usually by day, so date-bounded queries read only the partitions in range.[^bq-partitioned-tables]\n- **Filter with Constant Expressions**: Partitions are pruned only when the filter on the partitioning column is a constant expression. A filter whose value comes from table data, such as a subquery, forces a scan of every partition. Keep other columns out of the partition filter expression as well.[^bq-query-partitions]\n- **Require Partition Filters**: Set `require_partition_filter = TRUE` on large tables so a query without a usable filter on the partitioning column fails instead of scanning the full history.[^bq-create-partitions]\n- **Expire Old Partitions**: Set `partition_expiration_days` so partitions past their retention period are dropped automatically rather than removed with large `DELETE` statements.[^bq-create-partitions]\n- **Order Clustering Columns Deliberately**: Column order sets the sort precedence. A query that filters on the first clustering column, or on the first and second together, benefits most, while a filter on only a later column benefits less.[^bq-clustered-tables]\n- **Treat Estimates as Upper Bounds**: A dry run reflects partition pruning before execution, but block pruning from clustering is known only after the query runs. Measure the real effect with [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md).[^bq-clustered-tables]\n\n## Reference Table Definition\n\nThis is the layout that the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) specifies for `analytics.events`: daily partitions on `event_ts`, clustering by tenant and then event type, a mandatory partition filter, and a 400-day partition expiry.\n\n`​``sql\nCREATE TABLE analytics.events\n(\n  event_id   STRING    NOT NULL,\n  event_ts   TIMESTAMP NOT NULL,\n  tenant_id  STRING    NOT NULL,\n  event_type STRING    NOT NULL,\n  session_id STRING,\n  payload    JSON\n)\nPARTITION BY DATE(event_ts)\nCLUSTER BY tenant_id, event_type\nOPTIONS (\n  require_partition_filter = TRUE,\n  partition_expiration_days = 400\n);\n`​``\n\nA query that filters on `event_ts \u003e= TIMESTAMP('[..]')` and `tenant_id = 'tenant-042'` reads only the partitions from November 1 onward and, within them, mostly the blocks that hold that tenant.\n\n## Choosing Between the Two\n\n| Need | Partitioning | Clustering |\n| :--- | :--- | :--- |\n| Accurate bytes estimate before the query runs | Yes, from a dry run | No, known only after execution |\n| Lifecycle by date, such as expiration or overwriting one day | Yes | No |\n| Filters on high-cardinality columns | Poor fit | Strong fit |\n| Several filter columns at once | One partitioning column | Up to four columns |\n| Small amount of data per partition, roughly under 10 GB | Avoid finer partitions | Preferred |\n\nLarge event tables often combine both: daily partitions on event time for lifecycle and pruning, and clustering on the tenant and event type keys that dashboards filter.[^bq-partitioned-tables]\n\n## Related Notes\n\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) (deprecated predecessor)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 313.52, "y": 20.73, "z": 54.13}, {"id": "wiki/concepts/Cloud Run Serverless Containers.md", "label": "Cloud Run Serverless Containers", "baseName": "Cloud Run Serverless Containers", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "stable", "updated": "", "tags": ["gcp/compute", "architecture/serverless", "architecture/containers"], "aliases": [], "inDegree": 10, "outDegree": 12, "degree": 22, "pagerank": 0.4524, "isOrphan": false, "excerpt": "Cloud Run runs a container image in one of two shapes. A service answers HTTP, gRPC, WebSocket, and event push requests on a managed HTTPS endpoint. A job runs one or more tasks to completion and then exits. Google Cloud provisions the instances, terminates TL...", "markdown": "# Cloud Run Serverless Containers\n\n[Cloud Run](../entities/Cloud%20Run.md) runs a container image in one of two shapes. A **service** answers HTTP, gRPC, WebSocket, and event-push requests on a managed HTTPS endpoint. A **job** runs one or more tasks to completion and then exits. Google Cloud provisions the instances, terminates TLS, and scales capacity, so there are no clusters, node pools, or load balancers to operate.[^run-overview]\n\n## Request Flow\n\n`​``mermaid\nflowchart LR\n  Client[\"Client or webhook\"] --\u003e Endpoint[\"HTTPS endpoint\"]\n  Endpoint --\u003e|\"stable share\"| Stable[\"Revision 12 (stable)\"]\n  Endpoint --\u003e|\"canary share\"| Canary[\"Revision 13 (canary)\"]\n  Stable --\u003e Topic[\"Pub/Sub topic\"]\n  Canary --\u003e Topic\n  Scheduler[\"Cloud Scheduler\"] --\u003e Job[\"Cloud Run job\"]\n  Job --\u003e Warehouse[(\"BigQuery\")]\n`​``\n\n## Key Architectural Properties\n\n- **Container Contract**: A service container listens on the port named in the `PORT` environment variable. Its writable file system lives in memory and disappears with the instance, so durable state belongs in a managed store.[^run-contract]\n- **Request-Driven Autoscaling**: Cloud Run adds instances as request concurrency and CPU utilization climb, and removes them as traffic falls, down to zero unless minimum instances are set. Minimum instances trade idle capacity for fewer cold starts.[^run-autoscaling]\n- **Bounded Fan-Out**: A maximum instance count caps how far a revision scales, which protects downstream systems with fixed connection budgets such as [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).[^run-max-instances]\n- **Concurrency per Instance**: One instance serves many requests at once, up to 1,000. Lower the limit for CPU-heavy or non-thread-safe code and raise it for I/O-bound handlers.[^run-concurrency]\n- **Immutable Revisions**: Every deployment creates a new revision. Traffic can be split across revisions by percentage, sent to a tagged revision for testing, or moved back to a known-good revision in one step, which is the basis of [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).[^run-traffic]\n- **Jobs for Batch Work**: Jobs run parallel tasks to completion, so scheduled exports and backfills can reuse the service's container image and identity model.[^run-jobs]\n- **Keyless Service Identity**: Each service or job runs as an IAM service account, and client libraries fetch short-lived tokens from the metadata server. Give every service its own least-privilege account and keep JSON keys out of the image, as described in [Workload Identity Federation](Workload%20Identity%20Federation.md).[^run-identity]\n\n## When to Use It\n\n- **Good Fit**: Stateless APIs, webhook receivers, push handlers for [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md), and scheduled batch jobs whose state lives in [BigQuery](../entities/BigQuery.md), [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), or another managed store.\n- **Poor Fit**: Workloads that need the Kubernetes API, custom operators, DaemonSets, or StatefulSets with persistent volumes. Run those on [GKE Autopilot](GKE%20Autopilot.md), and settle borderline cases with the [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md).\n- **Downstream Storage**: Rows that services and jobs write should land in tables designed with [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md), so analytical reads stay bounded as history grows.\n\n## Related Notes\n\n- [Cloud Run](../entities/Cloud%20Run.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md)\n- [Workload Identity Federation](Workload%20Identity%20Federation.md)\n- [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md)\n- [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 164.85, "y": 106.29, "z": -18.98}, {"id": "wiki/concepts/Event-Driven PubSub Pipelines.md", "label": "Event-Driven PubSub Pipelines", "baseName": "Event-Driven PubSub Pipelines", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "stable", "updated": "", "tags": ["gcp/messaging", "architecture/event-driven", "reliability/backpressure"], "aliases": [], "inDegree": 14, "outDegree": 10, "degree": 24, "pagerank": 0.6468, "isOrphan": false, "excerpt": "An event driven pipeline puts a Pub/Sub topic between the services that produce events and the services that act on them. Producers publish and move on. Each subscription attached to the topic receives the topic's messages and lets its consumer work at its own...", "markdown": "# Event-Driven PubSub Pipelines\n\nAn event-driven pipeline puts a [Pub/Sub](../entities/Cloud%20PubSub.md) topic between the services that produce events and the services that act on them. Producers publish and move on. Each subscription attached to the topic receives the topic's messages and lets its consumer work at its own pace, so a slow or failing consumer holds back neither ingestion nor the other subscriptions.[^pubsub-overview]\n\n## Pipeline Shape\n\nThe diagram follows the pipeline in the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md): one topic, a push subscription for a stateless loader, and an ordered pull subscription for a stateful sessionizer.\n\n`​``mermaid\nflowchart LR\n  Ingest[\"Ingest API (Cloud Run)\"] --\u003e|\"publish, ordering key = session ID\"| Topic[\"events-raw topic\"]\n  Topic --\u003e PushSub[\"loader-push subscription\"]\n  Topic --\u003e PullSub[\"sessionizer-pull subscription (ordered)\"]\n  PushSub --\u003e|\"HTTPS POST with OIDC token\"| Loader[\"Loader (Cloud Run)\"]\n  PullSub --\u003e|\"streaming pull with flow control\"| Sessionizer[\"Sessionizer (GKE Autopilot)\"]\n  Loader --\u003e Events[(\"BigQuery analytics.events\")]\n  Sessionizer --\u003e Sessions[(\"BigQuery analytics.sessions\")]\n  PushSub -.-\u003e|\"after 5 failed deliveries\"| Dead[\"events-dead-letter topic\"]\n  PullSub -.-\u003e Dead\n`​``\n\n## Pull Versus Push Delivery\n\n| Aspect | Pull subscription | Push subscription |\n| :--- | :--- | :--- |\n| Who starts delivery | The subscriber client requests messages | Pub/Sub sends an HTTPS POST to an endpoint |\n| Flow control | The client caps outstanding messages and bytes | Pub/Sub grows or shrinks a push window based on endpoint success |\n| Acknowledgement | Explicit ack, with deadlines extended by the client library | A successful HTTP response acknowledges the message |\n| Exactly-once delivery | Supported, including StreamingPull | Not supported |\n| Typical consumer | Long-running workers on [GKE Autopilot](GKE%20Autopilot.md) | Request-driven handlers on [Cloud Run](Cloud%20Run%20Serverless%20Containers.md) |\n\n- **Choose Pull** when consumers need high throughput, exactly-once delivery, or tight control over how much work is in flight.[^pubsub-pull][^pubsub-exactly-once]\n- **Choose Push** when the consumer is an HTTPS service that should scale with message volume. Keep the endpoint private and have the subscription attach a Google-signed OpenID Connect token for a dedicated service account that holds only the invoker role.[^pubsub-push][^pubsub-push-auth]\n- **Skip the Consumer** when messages only need to land in [BigQuery](../entities/BigQuery.md): a BigQuery subscription writes messages to an existing table as they arrive, with no subscriber code to run.[^pubsub-bigquery]\n\n## Ordering Keys\n\nMessages that share an ordering key, such as a session or account ID, arrive in publish order when they are published in the same region and the subscription has message ordering enabled. Plan for the trade-offs:[^pubsub-ordering]\n\n- **Throughput per Key**: Publishing on any single ordering key is limited to 1 MBps, so prefer high-cardinality keys over one global key.\n- **Ordering Is per Subscription**: Only subscriptions with ordering enabled preserve order. Other subscriptions on the same topic receive the same messages without that guarantee.\n- **Cascading Redelivery**: Redelivering one message also redelivers every later message for that key, even ones already acknowledged, so ordered consumers must be idempotent.\n- **Head-of-Line Blocking**: Unacknowledged messages for one key can delay delivery for other keys. Keep handlers fast, and note that dead-letter forwarding is best effort when combined with ordering.\n\n## Acknowledgement, Retries, and Dead Letters\n\n- **At-Least-Once by Default**: Every subscription type delivers at least once, with no ordering guarantee unless ordering is enabled. A message that is not acknowledged within its ack deadline (10 seconds by default, up to 600 seconds) is delivered again, so consumers must tolerate duplicates. The [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) pattern makes that safe.[^pubsub-subscriptions][^pubsub-properties]\n- **Retry with Backoff**: A retry policy with exponential backoff spaces out redeliveries after negative acknowledgements or expired deadlines instead of retrying immediately.[^pubsub-properties]\n- **Dead-Letter Topics**: After a configurable number of delivery attempts, from 5 to 100, Pub/Sub forwards the message to a dead-letter topic, where it can be inspected and replayed without blocking the main flow.[^pubsub-dead-letter]\n\n## Backpressure\n\n- **Pull Consumers**: Flow control caps outstanding messages and bytes per client. When a limit is reached, the client library stops requesting messages until work drains, and the backlog waits in the subscription.[^pubsub-flow-control]\n- **Push Consumers**: Pub/Sub sizes concurrent push requests with a slow-start algorithm, widening the push window on success and narrowing it on failure. A run of negative acknowledgements triggers a push backoff that pauses delivery briefly.[^pubsub-push]\n- **Bound the Handler**: Cap the [Cloud Run](../entities/Cloud%20Run.md) handler with a maximum instance count so a surge cannot exhaust connections to [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).[^run-max-instances]\n- **Watch the Backlog**: Alert on the age of the oldest unacknowledged message, not only on message counts, because age shows directly when consumers fall behind.[^pubsub-monitoring]\n\n## Related Notes\n\n- [Cloud PubSub](../entities/Cloud%20PubSub.md)\n- [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 130.37, "y": -189.0, "z": 13.45}, {"id": "wiki/concepts/GKE Autopilot.md", "label": "GKE Autopilot", "baseName": "GKE Autopilot", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "stable", "updated": "", "tags": ["gcp/kubernetes", "architecture/containers", "operations/managed-infrastructure"], "aliases": [], "inDegree": 9, "outDegree": 8, "degree": 17, "pagerank": 0.3678, "isOrphan": false, "excerpt": "GKE Autopilot is a mode of operation for Google Kubernetes Engine in which Google Cloud runs the nodes. It sizes capacity from the resource requests in your Pod specifications and manages node configuration, autoscaling, upgrades, and security constraints. Tea...", "markdown": "# GKE Autopilot\n\nGKE Autopilot is a mode of operation for [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) in which Google Cloud runs the nodes. It sizes capacity from the resource requests in your Pod specifications and manages node configuration, autoscaling, upgrades, and security constraints. Teams keep the full Kubernetes API but own workloads rather than virtual machines.[^autopilot-overview][^autopilot-comparison]\n\n## Operating Model\n\n- **Pod-Centric Capacity**: Autopilot configures nodes from the requests your containers declare. It assigns default requests to containers that omit them and enforces minimum and maximum values that depend on the compute class or hardware a Pod asks for, so explicit requests keep scheduling predictable.[^autopilot-requests]\n- **Hardened by Default**: Autopilot blocks privileged containers (apart from verified partner tooling) and SSH access to nodes, and enables Workload Identity Federation for GKE so Pods cannot read sensitive node metadata. Pods reach Google Cloud APIs with short-lived tokens instead of exported keys, as covered in [Workload Identity Federation](Workload%20Identity%20Federation.md).[^autopilot-security]\n- **Managed Upgrades**: Every Autopilot cluster is enrolled in a release channel, Regular by default, and Google Cloud upgrades the control plane and nodes within the maintenance windows and exclusions you set.[^autopilot-overview][^gke-release-channels]\n- **Regional and Shielded**: Autopilot clusters are regional, with Shielded GKE Nodes and Secure Boot preconfigured.[^autopilot-comparison]\n\n## Compute Selection Guide\n\n| Criterion | [Cloud Run](Cloud%20Run%20Serverless%20Containers.md) | GKE Autopilot |\n| :--- | :--- | :--- |\n| Unit of deployment | Service revision or job | Pod, Deployment, StatefulSet, or Job |\n| API surface | Cloud Run Admin API and service YAML | Full Kubernetes API, CRDs, and operators |\n| Scaling signal | Request concurrency and CPU, down to zero | Pod autoscalers, with nodes provisioned from Pod requests |\n| State | External stores only | StatefulSets with persistent volumes |\n| Networking controls | Ingress settings, IAM invoker checks, VPC egress | Services, Gateway API, and network policies |\n| Workload identity | Service account attached to the service | Kubernetes ServiceAccount through Workload Identity Federation for GKE |\n| Best fit | Stateless APIs, push handlers, batch jobs | Long-running services, sidecar-heavy Pods, Kubernetes-native tooling |\n\nThe [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) turns these criteria into a decision path. Many platforms run both. In the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md), the ingest API and loader run on [Cloud Run](../entities/Cloud%20Run.md), while the sessionizer runs on Autopilot because it holds open sessions in memory, keeps a long-lived streaming pull connection, and scales on subscription backlog rather than request rate.\n\n## Related Notes\n\n- [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md)\n- [Workload Identity Federation](Workload%20Identity%20Federation.md)\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 56.43, "y": -10.63, "z": -117.6}, {"id": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "label": "Legacy Unpartitioned Daily Batch Table", "baseName": "Legacy Unpartitioned Daily Batch Table", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "deprecated", "updated": "", "tags": ["gcp/data", "lifecycle/deprecated", "anti-pattern/full-table-scan"], "aliases": [], "inDegree": 8, "outDegree": 5, "degree": 13, "pagerank": 0.4053, "isOrphan": false, "excerpt": "[!WARNING] Deprecated This layout is superseded by BigQuery Partitioning and Clustering. The note stays in the vault so that older runbooks and queries that mention it still resolve, and so that the migration path below is easy to find. In this layout, a night...", "markdown": "# Legacy Unpartitioned Daily Batch Table\n\n\u003e [!WARNING] Deprecated\n\u003e This layout is superseded by [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md). The note stays in the vault so that older runbooks and queries that mention it still resolve, and so that the migration path below is easy to find.\n\nIn this layout, a nightly batch job loads the previous day's export into a single unpartitioned [BigQuery](../entities/BigQuery.md) table, appending each day's rows and occasionally reloading the whole table. A common variant writes one table per day, such as `events_20261117`, and queries them with wildcard tables. Both work while data is small. Neither scales.\n\nThe [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records a concrete case: `analytics.events_daily_batch`, three years of nightly appends that every query read in full, retired in favor of the day-partitioned `analytics.events` table fed by streaming.\n\n## Why It Was Retired\n\n- **Every Query Scans Everything**: Without a partitioning column there is nothing to prune, so a query for yesterday's events reads the full history and bytes processed grow with every nightly load.[^bq-partitioned-tables]\n- **No Partition Filter Enforcement**: `require_partition_filter` applies only to partitioned tables, so nothing stops a dashboard from running full scans. The [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) treats this layout as a violation.[^bq-create-partitions]\n- **Retention Means Rewrites**: Removing old data takes `DELETE` statements over the whole table instead of letting partitions expire on their own.\n- **Reloads Are Not Idempotent**: Rerunning a failed night appends the same rows a second time unless the job deletes them first, because there is no single partition to overwrite.\n- **Date-Sharded Variant**: Per-day tables make BigQuery keep a separate schema and metadata for each shard, and may require a permission check on every table a query touches, which adds query overhead. Partitioned tables perform better.[^bq-partitioned-tables]\n\n## Migration Path\n\n1. **Backfill the Replacement**: Copy history into a partitioned and clustered table with `INSERT ... SELECT` from the legacy table, or create one with `CREATE TABLE ... PARTITION BY ... CLUSTER BY ... AS SELECT`, following [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md). Set `require_partition_filter` and a partition expiration from day one.[^bq-create-partitions]\n2. **Convert Shards**: For the date-sharded variant, the `bq partition` command converts a set of shards into a single ingestion-time partitioned table.[^bq-create-partitions]\n3. **Keep Readers Working**: Repoint dashboards to a compatibility view, such as `analytics.events_daily_batch_v`, that selects from the new table. Queries through the view must now carry a date filter.\n4. **Run Side by Side**: Keep both tables for a validation window, compare daily row counts, and confirm pruning with [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md).\n5. **Retire the Batch Load**: Stop the nightly load, then delete the legacy table. If a batch feed has to stay, point it at the day's partition with a partition decorator and load with `--replace=true`, so a rerun overwrites that one day instead of duplicating it.[^bq-load-partitions]\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md) (replacement)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md)\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 203.07, "y": -247.54, "z": -33.34}, {"id": "wiki/concepts/Workload Identity Federation.md", "label": "Workload Identity Federation", "baseName": "Workload Identity Federation", "group": "concept", "color": "#34A853", "badge": "Concept", "type": "concept", "status": "stable", "updated": "", "tags": ["gcp/security", "security/identity", "security/keyless"], "aliases": [], "inDegree": 14, "outDegree": 7, "degree": 21, "pagerank": 0.6361, "isOrphan": false, "excerpt": "A service account key is a long lived bearer credential: anyone who copies the JSON file can act as that service account until someone notices and revokes the key. Keyless authentication removes the file. Each workload proves who it is with a credential its pl...", "markdown": "# Workload Identity Federation\n\nA service account key is a long-lived bearer credential: anyone who copies the JSON file can act as that service account until someone notices and revokes the key. Keyless authentication removes the file. Each workload proves who it is with a credential its platform already issues, and Google Cloud trades that credential for a short-lived access token.[^iam-key-practices]\n\n- **On Google Cloud Runtimes**: [Cloud Run](../entities/Cloud%20Run.md) and similar platforms do this for you. The workload runs as an attached service account, and the metadata server issues its tokens.[^run-identity]\n- **Everywhere Else**: For [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) Pods and workloads outside Google Cloud, Workload Identity Federation does the trade. The workload presents a Kubernetes ServiceAccount token, an OIDC token, or a SAML assertion to the Security Token Service, which verifies it and returns a federated token under the OAuth 2.0 token exchange specification.[^iam-wif]\n\n## How the Exchange Works\n\n`​``mermaid\nflowchart LR\n  subgraph Workloads[\"Workloads\"]\n    Run[\"Cloud Run service\"]\n    Pod[\"GKE Pod\"]\n    Ext[\"CI or on-premises job\"]\n  end\n  Run --\u003e|\"metadata server\"| Token[\"Short-lived access token\"]\n  Pod --\u003e|\"GKE metadata server and STS\"| Token\n  Ext --\u003e|\"OIDC or SAML token to STS\"| Token\n  Token --\u003e APIs[\"Google Cloud APIs\"]\n  Token --\u003e SQL[\"Cloud SQL IAM database login\"]\n`​``\n\n1. **Trust**: A workload identity pool trusts an identity provider. Attribute mappings translate claims in the provider's tokens into Google Cloud attributes, and an attribute condition, written in CEL, rejects any credential whose attributes do not match.[^iam-wif]\n2. **Exchange**: The workload sends its token to the Security Token Service and receives a short-lived federated token in return.[^iam-wif]\n3. **Authorize**: IAM roles are granted to the federated principal directly, or the principal is allowed to impersonate a service account. Neither path involves an exported key.[^iam-wif]\n\n## Keyless Paths by Runtime\n\n| Runtime | Keyless mechanism | Identity that IAM sees |\n| :--- | :--- | :--- |\n| [Cloud Run](../entities/Cloud%20Run.md) service or job | Attached service account, tokens from the metadata server | The attached service account |\n| [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) Pod | Workload Identity Federation for GKE, enabled by default on [GKE Autopilot](GKE%20Autopilot.md) | A principal for the Kubernetes ServiceAccount, or a service account it impersonates |\n| CI/CD or on-premises job | Workload identity pool with an OIDC or SAML 2.0 provider | A federated principal built from mapped token attributes |\n| [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) login | Automatic IAM database authentication through the Cloud SQL Auth Proxy or a language connector | An IAM database user named after the service account |\n\n- **Cloud Run**: Give each service and job its own user-managed service account instead of the Compute Engine default account, and never point `GOOGLE_APPLICATION_CREDENTIALS` at a key file. Client libraries request tokens from the instance metadata server automatically.[^run-identity]\n- **GKE**: Enabling the feature creates a fixed workload identity pool named `PROJECT_ID.svc.id.goog`. Grant roles to principals such as `principal://iam.googleapis.com/projects/PROJECT_NUMBER/locations/global/workloadIdentityPools/PROJECT_ID.svc.id.goog/subject/ns/NAMESPACE/sa/KSA_NAME`. The GKE metadata server on every node intercepts credential requests from Pods and obtains tokens for the Pod's Kubernetes ServiceAccount rather than the node's service account.[^gke-wif]\n- **Deployment Pipelines**: Federate the CI/CD system's OIDC tokens and pin attribute conditions to the exact repository and branch, so the pipeline needs no long-lived deploy key.[^iam-wif-pipelines]\n- **Cloud SQL for PostgreSQL**: With automatic IAM database authentication, the connector requests and refreshes one-hour OAuth 2.0 access tokens and presents them in place of a password. A service account's database user is its email without the `.gserviceaccount.com` suffix, for example `events-loader@my-project.iam`.[^sql-iam-auth]\n\n## SPIFFE Identities for Workload-to-Workload mTLS\n\nFederation covers calls to Google Cloud APIs. For calls between workloads, managed workload identities, which are built on SPIFFE and in Preview for GKE at the time of writing, provision X.509 credentials and trust anchors from Certificate Authority Service so services can authenticate each other over mutual TLS. A GKE workload's SPIFFE ID uses the same pool as its trust domain, in the form `spiffe://PROJECT_ID.svc.id.goog/ns/NAMESPACE/sa/KSA_NAME`. The identity a Pod presents to Google Cloud APIs and the identity it presents to its peers therefore stay aligned, and neither depends on a shared secret.[^managed-wi]\n\n## Guardrails\n\n- **Block Key Creation**: Enforce the `iam.managed.disableServiceAccountKeyCreation` organization policy constraint so new keys cannot be created, then find and delete the keys that already exist.[^org-policy-keys][^iam-key-practices]\n- **Constrain Federation**: Write attribute conditions that pin the exact repository, branch, or workload, so a token from an unrelated user of the same identity provider cannot be exchanged.[^iam-wif]\n- **One Identity per Workload**: Give each application its own single-purpose service account so audit logs stay attributable and a compromised workload cannot borrow another workload's permissions.[^iam-sa-practices]\n\n## Related Notes\n\n- [Cloud Run](../entities/Cloud%20Run.md)\n- [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md)\n- [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 383.15, "y": -55.16, "z": -110.41}, {"id": "wiki/concepts/index.md", "label": "Core Concepts", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 1, "outDegree": 9, "degree": 10, "pagerank": 0.0188, "isOrphan": false, "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery Partition Pruning Check: Attested BigQuery SQL computation that ranks recent single table queries on partitioned tables by the share of the table they scanned, exposing partition filte...", "markdown": "# Core Concepts\n\nOKF v0.3 subdirectory index for `wiki/concepts/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md): Attested BigQuery SQL computation that ranks recent single-table queries on partitioned tables by the share of the table they scanned, exposing partition filters that fail to prune.\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md): Table layout techniques in BigQuery that divide data by a partitioning column and sort storage blocks by clustering columns, so filtered queries read less data and finish faster.\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md): Request-driven container platform that runs stateless services and run-to-completion jobs on Google Cloud, scaling from zero without cluster operations.\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md): Design principles for decoupling producers and consumers with Pub/Sub topics and subscriptions, covering pull and push delivery, ordering keys, acknowledgement, dead-lettering, and backpressure.\n- [GKE Autopilot](GKE%20Autopilot.md): Mode of Google Kubernetes Engine in which Google Cloud provisions, scales, upgrades, and hardens the nodes, so teams operate Kubernetes workloads rather than virtual machines.\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md): Deprecated BigQuery layout in which a nightly batch job appends each day's export to one unpartitioned table, forcing full-table scans; superseded by partitioned and clustered tables.\n- [Workload Identity Federation](Workload%20Identity%20Federation.md): Keyless authentication in which workloads trade platform-issued OIDC, SAML, or Kubernetes credentials for short-lived Google Cloud tokens instead of storing service account JSON keys.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 162.74, "y": -54.45, "z": 72.93}, {"id": "wiki/entities/BigQuery.md", "label": "BigQuery", "baseName": "BigQuery", "group": "entity", "color": "#4285F4", "badge": "Entity", "type": "entity", "status": "stable", "updated": "", "tags": ["gcp/analytics", "gcp/bigquery", "entity/product"], "aliases": [], "inDegree": 17, "outDegree": 12, "degree": 29, "pagerank": 0.9249, "isOrphan": false, "excerpt": "BigQuery is Google Cloud's fully managed data platform for analytics. Its serverless architecture lets you query data with SQL without managing infrastructure, and its compute and storage layers are separate, so each can allocate resources without affecting th...", "markdown": "# BigQuery\n\n**BigQuery** is Google Cloud's fully managed data platform for analytics. Its serverless architecture lets you query data with SQL without managing infrastructure, and its compute and storage layers are separate, so each can allocate resources without affecting the other.[^bq-overview]\n\n## Key Capabilities\n\n- **Partitioned tables**: A table can be divided into partitions by a time-unit column, by ingestion time, or by an integer range. When a query filters on the partitioning column, BigQuery scans the matching partitions and skips the rest, a process called pruning.[^bq-partitioned-tables]\n- **Clustered tables**: Data is sorted in storage blocks by up to four clustering columns, so queries that filter or aggregate on those columns scan only the relevant blocks. The order of the columns matters.[^bq-clustered-tables]\n- **Streaming ingestion**: The Storage Write API appends rows over a streaming connection. Its default stream gives at-least-once semantics, and application-created streams add exactly-once writes through stream offsets.[^bq-write-api]\n- **Job metadata as data**: The `INFORMATION_SCHEMA.JOBS` view returns one row per job, including the submitting user and the bytes processed, and keeps 180 days of history.[^bq-jobs-view]\n- **Access control with IAM**: Roles can be granted on projects, datasets, tables, and views.[^bq-access-control]\n\n## Role in the Reference Architecture\n\nBigQuery is the analytical store in the design brief and the subject of the governance notes. The settings below come from those two sources.[^design-brief][^governance-notes]\n\n| Decision | Setting | Stated in |\n| :--- | :--- | :--- |\n| Partitioning | Daily, on `event_ts` | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Clustering | `tenant_id`, then `event_type` | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Ingestion | Storage Write API appends from the loader | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Partition filter | Required on every partitioned table in the `analytics` dataset | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n| Retention | Raw event partitions expire after 400 days | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n| Verification | Weekly pruning check over the last 7 days of jobs | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n\nThree notes build on this table layout. [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) explains it, [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) enforces it, and [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures whether queries benefit from it. The table it replaces is described in [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md).\n\n## Operating Notes\n\n- **Expect duplicates upstream**: Delivery into the events table is at-least-once. Consumers that need exact counts read through a view that keeps one row per `event_id`.[^design-brief] See [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Grant to groups, write as services**: Analysts read through group grants at dataset level, and only pipeline service accounts can write.[^governance-notes]\n- **Protect personal columns**: The governance notes put policy tags on user-level columns and row-level policies on tenant-facing reports.[^governance-notes]\n- **Label for attribution**: Datasets and query jobs carry `team`, `env`, and `data_domain` labels, so the job history can be grouped by owner.[^governance-notes]\n- **Know the upstream path**: Events reach BigQuery from [Pub/Sub](Cloud%20PubSub.md) through a loader on [Cloud Run](Cloud%20Run.md). See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n\n## Related Notes\n\n- Concepts: [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md), [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md)\n- Pattern: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- Sources: [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md), [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -313.33, "y": -220.18, "z": -40.75}, {"id": "wiki/entities/Cloud PubSub.md", "label": "Cloud PubSub", "baseName": "Cloud PubSub", "group": "entity", "color": "#4285F4", "badge": "Entity", "type": "entity", "status": "stable", "updated": "", "tags": ["gcp/messaging", "architecture/event-driven", "entity/product"], "aliases": [], "inDegree": 14, "outDegree": 10, "degree": 24, "pagerank": 0.6799, "isOrphan": false, "excerpt": "Pub/Sub is Google Cloud's asynchronous messaging service. It decouples the services that produce messages from the services that process them: publishers send messages to a topic, and subscribers receive them through subscriptions.[^pubsub overview] The produc...", "markdown": "# Cloud PubSub\n\n**Pub/Sub** is Google Cloud's asynchronous messaging service. It decouples the services that produce messages from the services that process them: publishers send messages to a topic, and subscribers receive them through subscriptions.[^pubsub-overview] The product name is written Pub/Sub. This note is titled `Cloud PubSub` only because a file name cannot contain a slash.\n\n## Delivery Model\n\nA subscription's type decides how messages reach the consumer.[^pubsub-subscriptions]\n\n| Subscription type | How messages arrive | Consumer in the design brief |\n| :--- | :--- | :--- |\n| Push | Pub/Sub sends each message as an HTTPS request to a configured endpoint | Loader on [Cloud Run](Cloud%20Run.md) |\n| Pull | The subscriber client requests messages from Pub/Sub | Sessionizer on [GKE](Google%20Kubernetes%20Engine.md) |\n| Export | Pub/Sub writes messages directly to a destination such as a [BigQuery](BigQuery.md) table | Considered, not adopted |\n\nWith push delivery, the endpoint acknowledges a message by returning an HTTP success status. Any other response tells Pub/Sub to send the message again.[^pubsub-push]\n\n## Key Capabilities\n\n- **At-least-once by default**: Every subscription type delivers each message at least once, with no ordering guarantee unless you enable one. Consumers have to tolerate duplicates.[^pubsub-subscriptions]\n- **Ordering keys**: When ordering is enabled on a subscription, messages that share an ordering key and are published in the same region arrive in the order they were published. Publish throughput per ordering key is limited.[^pubsub-ordering]\n- **Dead-letter topics**: After a configured maximum number of delivery attempts (between 5 and 100), Pub/Sub forwards the message to a separate topic. The count is approximate, so treat it as a threshold and not an exact promise.[^pubsub-dead-letter]\n- **Exactly-once delivery**: Pull subscriptions can enable exactly-once delivery within a cloud region. Push and export subscriptions do not support it.[^pubsub-exactly-once]\n- **Replay**: Seeking a subscription to a snapshot or a timestamp replays previously acknowledged messages or purges a backlog in bulk.[^pubsub-replay]\n\n## Role in the Reference Architecture\n\nIn the design brief, Pub/Sub is the durable buffer between the ingest API and its consumers.[^design-brief]\n\n- **One topic, two subscriptions**: `events-raw` feeds a push subscription for the loader and a pull subscription, ordered by session ID, for the sessionizer.\n- **Success means published**: The ingest API returns a success status only after the publish call is acknowledged. The no-loss goal rests on this.\n- **Five attempts, then aside**: Both subscriptions forward a message to a dead-letter topic after five failed deliveries, and a separate subscription keeps those messages for inspection and replay.\n- **Trace context in attributes**: The publisher copies W3C trace context into message attributes so consumers can continue the trace. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\nThe trade-offs between push and pull are covered in [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md). The consumer-side contract is covered in [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n\n## Operating Notes\n\n- **Design for redelivery first**: The brief relies on an idempotency key and leaves exactly-once delivery as an open question for the pull subscription.[^design-brief]\n- **Keep ordering keys fine-grained**: A key that carries too much traffic becomes a bottleneck. The brief flags hot keys as a risk that needs a load test.[^design-brief]\n- **Watch the dead-letter topic**: Messages that land there are the ones the pipeline could not process. See [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md).\n- **Publish and subscribe without keys**: Publishers and subscribers authenticate with runtime identities. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Related Notes\n\n- Concept: [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md)\n- Pattern: [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -112.64, "y": -219.74, "z": 79.55}, {"id": "wiki/entities/Cloud Run.md", "label": "Cloud Run", "baseName": "Cloud Run", "group": "entity", "color": "#4285F4", "badge": "Entity", "type": "entity", "status": "stable", "updated": "", "tags": ["gcp/compute", "gcp/serverless", "entity/product"], "aliases": [], "inDegree": 16, "outDegree": 14, "degree": 30, "pagerank": 0.8023, "isOrphan": false, "excerpt": "Cloud Run is a managed compute platform that runs containers without requiring you to create a cluster or manage infrastructure. The resource types this vault refers to are services , which respond to HTTP requests and events, and jobs , which run tasks to com...", "markdown": "# Cloud Run\n\n**Cloud Run** is a managed compute platform that runs containers without requiring you to create a cluster or manage infrastructure. The resource types this vault refers to are *services*, which respond to HTTP requests and events, and *jobs*, which run tasks to completion. Cloud Run also offers worker pools for always-on, pull-based background work.[^run-overview]\n\n## Key Capabilities\n\n- **Request-driven autoscaling**: A service adds container instances as load rises and removes them as it falls, down to zero when the service is idle. Minimum and maximum instance limits bound that range.[^run-autoscaling]\n- **Concurrency per instance**: One instance can serve many requests at the same time. The limit is configurable up to 1,000 concurrent requests per instance.[^run-concurrency]\n- **Revisions and traffic control**: You choose which revisions receive traffic and in what percentages. That one mechanism covers gradual rollouts, traffic splits, and rollbacks.[^run-rollouts]\n- **Per-service identity**: Each service runs as a service account. Client libraries fetch short-lived access tokens for it from the instance metadata server, so no key file ships with the container.[^run-identity]\n- **Event delivery over HTTP**: A Pub/Sub push subscription can call a Cloud Run service directly, which turns an ordinary HTTP handler into an event consumer.[^run-pubsub]\n\n## Role in the Reference Architecture\n\nIn the event analytics design brief, two of the three components run on Cloud Run.[^design-brief]\n\n| Component | Trigger | Scales with | Related pattern |\n| :--- | :--- | :--- | :--- |\n| Ingest API | HTTPS requests from clients | Request concurrency | [Canary rollout](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Loader | Push delivery from [Pub/Sub](Cloud%20PubSub.md) | Delivery rate | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n\nThe brief keeps two ingest instances warm during business hours and lets the service scale to zero overnight. The third component, a stateful sessionizer, runs on [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md) instead. The brief's rule is to start on Cloud Run and move a component only when it needs something Cloud Run does not offer for that workload shape. [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) generalizes that rule.\n\n## Operating Notes\n\n- **Keep services stateless**: Idle instances can be removed at any time, so anything that must survive belongs in an external store such as [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](BigQuery.md).\n- **Protect downstream limits**: Fast scale-out multiplies database connections. The brief caps the loader's maximum instance count and keeps a small connection pool per instance.[^design-brief]\n- **Acknowledge after the work is durable**: For push delivery, the HTTP status is the acknowledgement. Return success only once the write has succeeded. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n- **Roll out in steps**: The brief moves traffic to a new revision at 5, 25, 50, and 100 percent, with a hold at each step.[^design-brief] See [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Continue the trace**: Pass the incoming trace context on every outbound call. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n- **Stay keyless**: The attached service identity is one case of the model described in [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Related Notes\n\n- Concept: [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -88.98, "y": -146.6, "z": 124.25}, {"id": "wiki/entities/Cloud SQL for PostgreSQL.md", "label": "Cloud SQL for PostgreSQL", "baseName": "Cloud SQL for PostgreSQL", "group": "entity", "color": "#4285F4", "badge": "Entity", "type": "entity", "status": "stable", "updated": "", "tags": ["gcp/databases", "gcp/postgresql", "entity/product"], "aliases": [], "inDegree": 14, "outDegree": 9, "degree": 23, "pagerank": 0.6636, "isOrphan": false, "excerpt": "Cloud SQL for PostgreSQL is Cloud SQL, Google Cloud's fully managed relational database service, running the PostgreSQL database engine. The service takes over database administration tasks, and applications connect with standard PostgreSQL clients.[^sql overv...", "markdown": "# Cloud SQL for PostgreSQL\n\n**Cloud SQL for PostgreSQL** is Cloud SQL, Google Cloud's fully managed relational database service, running the PostgreSQL database engine. The service takes over database administration tasks, and applications connect with standard PostgreSQL clients.[^sql-overview]\n\n## Key Capabilities\n\n- **High availability**: An instance configured for high availability is a regional instance with a primary and a standby in two zones. Every write is replicated synchronously to disks in both zones before the transaction is reported as committed.[^sql-ha]\n- **IAM database authentication**: A user or service account can sign in with an IAM access token in place of a database password.[^sql-iam-auth]\n- **Authorized, encrypted connections**: The Cloud SQL Auth Proxy uses IAM permissions to decide who can connect and encrypts the connection, with no need for authorized networks or manual SSL configuration.[^sql-auth-proxy]\n- **Documented paths from both runtimes**: Cloud Run and GKE each have a supported way to connect.[^sql-connect-run][^sql-connect-gke]\n\n## Role in the Reference Architecture\n\nIn the design brief, Cloud SQL for PostgreSQL holds the `processed_events` ledger that makes the loader idempotent. The ledger has a primary key on `event_id`.[^design-brief]\n\n| Step | Loader action | Effect |\n| :--- | :--- | :--- |\n| 1 | Look up the message's `event_id` in the ledger | If present, acknowledge and stop |\n| 2 | Append the row to [BigQuery](BigQuery.md) | The event becomes queryable |\n| 3 | Insert the `event_id` into the ledger | Later redeliveries are recognized |\n| 4 | Return success to [Pub/Sub](Cloud%20PubSub.md) | The message is acknowledged |\n\nA crash between steps 2 and 3 can leave a duplicate row. The brief accepts that window and handles it with a deduplicating view. [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) describes the general pattern.\n\nThe loader signs in with IAM database authentication, so the path from [Cloud Run](Cloud%20Run.md) to the database holds no stored password and no key file.[^design-brief] See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Operating Notes\n\n- **Respect connection limits**: Cloud SQL limits the number of concurrent connections, and every connection uses resources on both sides. Compute that scales out quickly can hit the limit, so the brief caps the loader's instance count and keeps a small pool per instance.[^sql-connections][^design-brief]\n- **Connect from GKE with a sidecar**: On [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md), the recommended setup runs the Auth Proxy as a sidecar container in the application's pod and supplies its identity through workload identity, not a key file.[^sql-connect-gke]\n- **Keep analytics elsewhere**: The ledger serves small, transactional lookups. Analytical queries over events belong in [BigQuery](BigQuery.md).\n\n## Related Notes\n\n- Pattern: [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- Concept: [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -99.59, "y": -235.23, "z": -41.1}, {"id": "wiki/entities/Google Kubernetes Engine.md", "label": "Google Kubernetes Engine", "baseName": "Google Kubernetes Engine", "group": "entity", "color": "#4285F4", "badge": "Entity", "type": "entity", "status": "stable", "updated": "", "tags": ["gcp/compute", "gcp/kubernetes", "entity/product"], "aliases": [], "inDegree": 10, "outDegree": 12, "degree": 22, "pagerank": 0.4704, "isOrphan": false, "excerpt": "Google Kubernetes Engine (GKE) is Google Cloud's managed Kubernetes service. Google operates the cluster control plane, and you deploy workloads through the standard Kubernetes API.[^gke overview] Aspect Autopilot Standard : : : Node management Google provisio...", "markdown": "# Google Kubernetes Engine\n\n**Google Kubernetes Engine (GKE)** is Google Cloud's managed Kubernetes service. Google operates the cluster control plane, and you deploy workloads through the standard Kubernetes API.[^gke-overview]\n\n## Modes of Operation\n\n| Aspect | Autopilot | Standard |\n| :--- | :--- | :--- |\n| Node management | Google provisions, scales, and upgrades nodes | You create and manage node pools |\n| What you configure | Pod specifications and resource requests | Pods, plus node machine types and scaling |\n| Baseline configuration | Google's best practices applied by default | Chosen by the cluster operator |\n| Typical fit | Teams that want Kubernetes APIs without node operations | Workloads that need manual control of nodes |\n\nAutopilot is the recommended way to use GKE.[^gke-autopilot] The mode is covered in depth in [GKE Autopilot](../concepts/GKE%20Autopilot.md).\n\n## Key Capabilities\n\n- **Managed upgrades**: A cluster enrolls in a release channel (Rapid, Regular, Stable, or Extended) and receives Kubernetes versions at the pace that channel defines.[^gke-release-channels]\n- **Autoscaling on workload signals**: Horizontal Pod autoscaling changes the replica count in response to CPU, memory, custom metrics, or external metrics such as the backlog of a message subscription.[^gke-hpa]\n- **Keyless workload identity**: Workload Identity Federation for GKE lets IAM policies grant Kubernetes workloads access to Google Cloud APIs without service account key files. It applies the model in [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) to pods inside a cluster.[^gke-workload-identity]\n- **Full Kubernetes surface**: Deployments, StatefulSets, Jobs, and custom resources work as they do on any Kubernetes cluster.[^gke-overview]\n\n## Role in the Reference Architecture\n\nThe design brief runs one component on GKE: the sessionizer, deployed to an Autopilot cluster.[^design-brief] Three properties moved it off [Cloud Run](Cloud%20Run.md):\n\n1. It holds open sessions in memory between messages.\n2. It keeps a long-lived streaming pull connection to [Pub/Sub](Cloud%20PubSub.md) and does not receive one HTTP request per message.\n3. It scales on subscription backlog, not on request rate.\n\nThe brief also records an open question: Cloud Run worker pools were not evaluated, and the decision should be revisited if they meet the same needs.[^design-brief] [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) compares the two runtimes criterion by criterion.\n\n## Operating Notes\n\n- **Size from measurements**: In Autopilot mode you configure resource requests, not nodes, so requests that match real usage matter more than they do when spare node capacity hides a bad estimate.\n- **Shut down cleanly**: On a termination signal, a pull subscriber should stop receiving, finish in-flight messages, and acknowledge them. Anything left unacknowledged is delivered again. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) and [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Reach databases without keys**: Pods connect to [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md) with their workload identity.\n- **Continue the trace**: Pull consumers read trace context from message attributes. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Related Notes\n\n- Concepts: [GKE Autopilot](../concepts/GKE%20Autopilot.md), [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -358.08, "y": -258.7, "z": 86.91}, {"id": "wiki/entities/index.md", "label": "Entities", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 1, "outDegree": 7, "degree": 8, "pagerank": 0.0188, "isOrphan": false, "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery: Google Cloud's fully managed, serverless data platform for SQL analytics, with partitioned and clustered tables, streaming ingestion, and queryable job metadata. Cloud PubSub: Pub/Sub...", "markdown": "# Entities\n\nOKF v0.3 subdirectory index for `wiki/entities/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery](BigQuery.md): Google Cloud's fully managed, serverless data platform for SQL analytics, with partitioned and clustered tables, streaming ingestion, and queryable job metadata.\n- [Cloud PubSub](Cloud%20PubSub.md): Pub/Sub, Google Cloud's asynchronous messaging service that decouples event producers from consumers through topics and push, pull, or export subscriptions.\n- [Cloud Run](Cloud%20Run.md): Google Cloud's managed platform for running containers as request-driven services and run-to-completion jobs without managing servers or clusters.\n- [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md): Google Cloud's fully managed PostgreSQL service, used in this vault as the transactional store behind an idempotent event consumer.\n- [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md): Google Cloud's managed Kubernetes service, offered in Autopilot and Standard modes, for workloads that need the full Kubernetes API.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 82.47, "y": 136.71, "z": -128.34}, {"id": "wiki/sources/BigQuery Governance Notes Summary.md", "label": "BigQuery Governance Notes Summary", "baseName": "BigQuery Governance Notes Summary", "group": "source", "color": "#78909C", "badge": "Source", "type": "source-summary", "status": "stable", "updated": "", "tags": ["source/working-notes", "gcp/bigquery", "governance/data"], "aliases": [], "inDegree": 10, "outDegree": 10, "degree": 20, "pagerank": 0.562, "isOrphan": false, "excerpt": "Distilled from BigQuery Governance Notes, working notes from a data platform governance review.[^governance notes] Slow dashboards and unclear access to user level columns had one root cause: a three year old unpartitioned table that every query read in full. ...", "markdown": "# BigQuery Governance Notes Summary\n\nDistilled from [BigQuery Governance Notes](../../raw/bigquery-governance-notes.md), working notes from a data platform governance review.[^governance-notes]\n\n## Thesis\n\nSlow dashboards and unclear access to user-level columns had one root cause: a three-year-old unpartitioned table that every query read in full. The notes deprecate that table and set twelve rules so that its replacement stays efficient to query and simple to audit.[^governance-notes]\n\n## Key Takeaways\n\n- **Deprecate, do not patch**: The nightly-appended table is retired in favor of a day-partitioned table fed by streaming. See [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) for the old design and [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) for the layout that replaces it.\n- **Make the efficient query the only query**: Partitioned tables require a partition filter, so a query without one fails and scans nothing. See [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md).\n- **Verify, do not assume**: A weekly check over job metadata lists the heaviest queries against the events table. See [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md).\n- **Groups and tags, not individuals**: Access is granted to groups at dataset level, personal columns carry policy tags, and tenant-facing reports read through row-level policies.\n- **Keyless pipelines**: Writers authenticate with the identity attached to their runtime. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Rules by Theme\n\n| Theme | Rules | What they require |\n| :--- | :--- | :--- |\n| Table layout | R1 to R4 | Partition on the most-filtered date column (daily by default), cluster on up to four columns in filter order, require a partition filter, expire raw event partitions after 400 days |\n| Scan guardrails | R5 to R7 | A maximum bytes billed value on scheduled and dashboard queries, daily query quotas per project and per user, a weekly pruning check over the last 7 days of jobs |\n| Access control | R8 to R11 | Group grants at dataset level, policy tags on `user_id`, `ip_address`, and `email`, row-level policies on `tenant_id`, no service account keys |\n| Attribution | R12 | `team`, `env`, and `data_domain` labels on datasets and query jobs |\n\n## Retirement Plan for the Legacy Table\n\n1. Backfill history into the partitioned table.\n2. Repoint dashboards to a compatibility view over the new table. Every query now has to carry a date filter.\n3. Run both tables side by side for 30 days and compare daily row counts.\n4. Stop the nightly load, then delete the legacy table.\n\n## Relationship to the Design Brief\n\nThe [Event Analytics Design Brief Summary](Event%20Analytics%20Design%20Brief%20Summary.md) specifies the partitioned events table from the pipeline side: day partitions on `event_ts`, clustering by tenant and event type, and a 400-day expiry. These notes extend that specification with the rules that govern the table once it exists: who can read which columns, how scans are capped, and how pruning is verified.[^governance-notes] The two sources agree on every setting they both mention.\n\n## Open Items\n\n- Should the pruning check block a deployment, or only report?\n- Does the short-lived `sandbox` dataset need the partition filter rule?\n- Who owns the policy tag taxonomy?\n\n## Where This Source Is Used\n\n- Entity: [BigQuery](../entities/BigQuery.md)\n- Concepts: [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md), [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md)\n- Pattern: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -210.14, "y": 240.9, "z": 99.14}, {"id": "wiki/sources/Event Analytics Design Brief Summary.md", "label": "Event Analytics Design Brief Summary", "baseName": "Event Analytics Design Brief Summary", "group": "source", "color": "#78909C", "badge": "Source", "type": "source-summary", "status": "stable", "updated": "", "tags": ["source/design-brief", "gcp/architecture", "architecture/event-driven"], "aliases": [], "inDegree": 19, "outDegree": 17, "degree": 36, "pagerank": 1.0, "isOrphan": false, "excerpt": "Distilled from Event Analytics Platform Design Brief, a pre implementation brief written by a cloud platform team.[^design brief] Replace a nightly batch copy with a streaming path so that a product event becomes queryable within a minute, and store events in ...", "markdown": "# Event Analytics Design Brief Summary\n\nDistilled from [Event Analytics Platform Design Brief](../../raw/event-analytics-design-brief.md), a pre-implementation brief written by a cloud platform team.[^design-brief]\n\n## Thesis\n\nReplace a nightly batch copy with a streaming path so that a product event becomes queryable within a minute, and store events in a layout where a query reads only the days it asks for. The brief accepts at-least-once delivery and makes it safe with an idempotency key. It does not try to guarantee exactly-once processing across every hop.[^design-brief]\n\n## Key Takeaways\n\n- **Acknowledge after durability**: The ingest API on [Cloud Run](../entities/Cloud%20Run.md) returns success only after [Pub/Sub](../entities/Cloud%20PubSub.md) has accepted the message. The no-loss goal rests on that ordering.\n- **One topic, two delivery modes**: A push subscription drives a stateless loader. A pull subscription with ordering keys feeds a stateful sessionizer. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n- **Idempotency over exactly-once**: The loader deduplicates on `event_id` with a ledger table in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), and messages that keep failing move to a dead-letter topic after five attempts. See [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Runtime by workload shape**: Stateless, request-driven components run on Cloud Run. The stateful, backlog-scaled sessionizer runs on [GKE Autopilot](../concepts/GKE%20Autopilot.md). See [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md).\n- **Storage that prunes**: The events table in [BigQuery](../entities/BigQuery.md) is partitioned by day, clustered by tenant and event type, and rejects queries that lack a partition filter. See [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md).\n- **No keys anywhere**: Every hop authenticates with an attached or federated identity. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Staged rollout**: A new revision takes 5, 25, 50, then 100 percent of traffic, and traffic returns to the previous revision if an objective is breached. See [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **One trace end to end**: Trace context travels in message attributes from the HTTP request to the warehouse write. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Component Map\n\n| Component | Runtime | Delivery | Why it runs there |\n| :--- | :--- | :--- | :--- |\n| Ingest API | [Cloud Run](../entities/Cloud%20Run.md) | HTTPS in, publish out | Stateless and bursty; scales to zero overnight |\n| Loader | [Cloud Run](../entities/Cloud%20Run.md) | Push subscription | One request per message; scales with delivery rate |\n| Sessionizer | [GKE](../entities/Google%20Kubernetes%20Engine.md) in [Autopilot](../concepts/GKE%20Autopilot.md) mode | Pull subscription with ordering keys | Holds session state in memory; scales on backlog |\n| Event store | [BigQuery](../entities/BigQuery.md) | Storage Write API appends | Day partitions, clustered by tenant and event type |\n| Deduplication ledger | [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | IAM-authenticated SQL connection | Primary key on `event_id` |\n\n## Targets Stated in the Brief\n\n| Goal | Target | Mechanism |\n| :--- | :--- | :--- |\n| Freshness | 95th percentile under 60 seconds from accepted request to queryable row | Streaming delivery and Storage Write API appends |\n| Durability | No loss after a success response | Publish is acknowledged before the API responds |\n| Burst tolerance | 5,000 events per second sustained, 10x bursts for up to 15 minutes | The topic buffers while consumers scale out |\n| Duplicates | At-least-once delivery, duplicates removable by `event_id` | Ledger lookup plus a deduplicating view |\n| Identity | No exported service account keys | Attached and federated identities |\n| Traceability | One trace per event | W3C trace context in message attributes |\n\n## How the Loader Stays Idempotent\n\n1. Look up the message's `event_id` in the ledger. If it is there, acknowledge and stop.\n2. Append the row to BigQuery.\n3. Insert the `event_id` into the ledger.\n4. Return a success status, which acknowledges the message.\n\nA crash between steps 2 and 3 can still leave a duplicate row. The brief accepts that window and points exact-count consumers at a view that keeps one row per `event_id`.[^design-brief]\n\n## Open Questions Carried Forward\n\n- **Connection pressure**: Scale-out of the loader multiplies PostgreSQL connections. The brief caps the instance count and keeps pools small.\n- **Hot ordering keys**: Publish throughput per ordering key is limited, so one very active session could lag. A load test is pending.\n- **Exactly-once delivery**: Would enabling it on the pull subscription remove the need for application-level deduplication in the sessionizer?\n- **BigQuery subscription**: Could a subscription that writes directly to BigQuery replace the loader for the raw table?\n- **Cloud Run worker pools**: Not evaluated. If they meet the sessionizer's state and scaling needs, the runtime decision should be revisited.\n\n## Where This Source Is Used\n\n- Entities: [Cloud Run](../entities/Cloud%20Run.md), [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md), [Cloud PubSub](../entities/Cloud%20PubSub.md), [BigQuery](../entities/BigQuery.md), [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- Companion source: [BigQuery Governance Notes Summary](BigQuery%20Governance%20Notes%20Summary.md) sets the storage rules that this brief assumes.", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": 144.29, "y": 378.85, "z": 62.81}, {"id": "wiki/sources/index.md", "label": "Source Summaries", "baseName": "index", "group": "anchor", "color": "#EA4335", "badge": "Anchor", "type": "anchor", "status": "stable", "updated": "", "tags": [], "aliases": [], "inDegree": 1, "outDegree": 4, "degree": 5, "pagerank": 0.0188, "isOrphan": false, "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery Governance Notes Summary: Summary of data platform governance notes for BigQuery: partitioning and clustering rules, scan guardrails, access control, and the retirement of a legacy unp...", "markdown": "# Source Summaries\n\nOKF v0.3 subdirectory index for `wiki/sources/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery Governance Notes Summary](BigQuery%20Governance%20Notes%20Summary.md): Summary of data platform governance notes for BigQuery: partitioning and clustering rules, scan guardrails, access control, and the retirement of a legacy unpartitioned batch table.\n- [Event Analytics Design Brief Summary](Event%20Analytics%20Design%20Brief%20Summary.md): Summary of a design brief for a streaming event analytics platform: Cloud Run ingestion, Pub/Sub delivery, an idempotent loader, a stateful sessionizer on GKE Autopilot, and day-partitioned BigQuery storage.\n", "sourcePlane": "local_vault", "canPromoteToAce": false, "ceRelPath": "", "remotePublished": false, "remoteConceptId": "", "remoteConceptUid": "", "remoteCohort": "", "remoteRevision": 0, "remotePublishedAt": "", "products": [], "layer": "L1", "authorId": "", "driveUrl": "", "x": -114.13, "y": -110.87, "z": -9.67}], "edges": [{"source": "index.md", "target": "purpose.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "log.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "raw/event-analytics-design-brief.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "raw/bigquery-governance-notes.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "index.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "raw/event-analytics-design-brief.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "raw/bigquery-governance-notes.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "purpose.md", "target": "log.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "wiki/concepts/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "wiki/entities/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "wiki/patterns/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "wiki/sources/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/index.md", "target": "wiki/synthesis/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "CONTRADICTS", "color": "#EA4335"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/patterns/index.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/Production Readiness and Observability Checklist.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/index.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/index.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/synthesis/index.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partition Pruning Check.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "SUPERSEDES", "color": "#FBBC04"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/BigQuery Partitioning and Clustering.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Cloud Run Serverless Containers.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Event-Driven PubSub Pipelines.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/GKE Autopilot.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "SUPERSEDES", "color": "#FBBC04"}, {"source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/Workload Identity Federation.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/concepts/index.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/BigQuery.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/entities/Cloud Run.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud PubSub.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/concepts/Cloud Run Serverless Containers.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud Run.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/entities/Cloud Run.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Cloud SQL for PostgreSQL.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/entities/Cloud Run.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/Google Kubernetes Engine.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/entities/index.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "EXTENDS", "color": "#00ACC1"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "raw/bigquery-governance-notes.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/concepts/BigQuery Partition Pruning Check.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/BigQuery Governance Notes Summary.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/concepts/Event-Driven PubSub Pipelines.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md", "type": "CORROBORATES", "color": "#34A853"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "COMPLEMENTS", "color": "#4285F4"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "raw/event-analytics-design-brief.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/entities/Cloud Run.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/entities/Cloud PubSub.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/entities/Cloud SQL for PostgreSQL.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/concepts/GKE Autopilot.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/entities/BigQuery.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/concepts/BigQuery Partitioning and Clustering.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/concepts/Workload Identity Federation.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/entities/Google Kubernetes Engine.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/Event Analytics Design Brief Summary.md", "target": "wiki/synthesis/Production Readiness and Observability Checklist.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/index.md", "target": "index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/index.md", "target": "wiki/index.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/index.md", "target": "wiki/sources/BigQuery Governance Notes Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}, {"source": "wiki/sources/index.md", "target": "wiki/sources/Event Analytics Design Brief Summary.md", "type": "LINKS_TO", "color": "#94a3b8"}]};
    </script>
    <script>
    (function() {
  ⋮
```

### graph-json

Arguments: `vault-graph examples/starter-vault --json`

stdout:

```diff
  ⋮
        "z": 110.52
      },
      {
-       "id": "wiki/index.md",
-       "label": "Wiki Index",
-       "baseName": "index",
-       "group": "anchor",
-       "color": "#EA4335",
-       "badge": "Anchor",
-       "type": "anchor",
-       "status": "stable",
-       "updated": "",
-       "tags": [],
-       "aliases": [],
-       "inDegree": 6,
-       "outDegree": 6,
-       "degree": 12,
-       "pagerank": 0.0852,
-       "isOrphan": false,
-       "excerpt": "Compiled knowledge directory for this OKF v0.3 bundle (see Master Index). Core Concepts: 7 notes in . Entities: 5 notes in . Architectural Patterns: 4 notes in . Source Summaries: 2 notes in . Synthesis: 3 notes in .",
-       "markdown": "# Wiki Index\n\nCompiled knowledge directory for this OKF v0.3 bundle (see [Master Index](../index.md)).\n\n## Sections\n\n- [Core Concepts](concepts/index.md): 7 notes in `wiki/concepts/`.\n- [Entities](entities/index.md): 5 notes in `wiki/entities/`.\n- [Architectural Patterns](patterns/index.md): 4 notes in `wiki/patterns/`.\n- [Source Summaries](sources/index.md): 2 notes in `wiki/sources/`.\n- [Synthesis](synthesis/index.md): 3 notes in `wiki/synthesis/`.\n",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 45.68,
-       "y": 114.39,
-       "z": -46.6
-     },
-     {
-       "id": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "label": "BigQuery Governance Notes Summary",
-       "baseName": "BigQuery Governance Notes Summary",
-       "group": "source",
-       "color": "#78909C",
-       "badge": "Source",
-       "type": "source-summary",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "source/working-notes",
-         "gcp/bigquery",
-         "governance/data"
-       ],
-       "aliases": [],
-       "inDegree": 10,
-       "outDegree": 10,
-       "degree": 20,
-       "pagerank": 0.562,
-       "isOrphan": false,
-       "excerpt": "Distilled from BigQuery Governance Notes, working notes from a data platform governance review.[^governance notes] Slow dashboards and unclear access to user level columns had one root cause: a three year old unpartitioned table that every query read in full. ...",
-       "markdown": "# BigQuery Governance Notes Summary\n\nDistilled from [BigQuery Governance Notes](../../raw/bigquery-governance-notes.md), working notes from a data platform governance review.[^governance-notes]\n\n## Thesis\n\nSlow dashboards and unclear access to user-level columns had one root cause: a three-year-old unpartitioned table that every query read in full. The notes deprecate that table and set twelve rules so that its replacement stays efficient to query and simple to audit.[^governance-notes]\n\n## Key Takeaways\n\n- **Deprecate, do not patch**: The nightly-appended table is retired in favor of a day-partitioned table fed by streaming. See [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) for the old design and [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) for the layout that replaces it.\n- **Make the efficient query the only query**: Partitioned tables require a partition filter, so a query without one fails and scans nothing. See [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md).\n- **Verify, do not assume**: A weekly check over job metadata lists the heaviest queries against the events table. See [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md).\n- **Groups and tags, not individuals**: Access is granted to groups at dataset level, personal columns carry policy tags, and tenant-facing reports read through row-level policies.\n- **Keyless pipelines**: Writers authenticate with the identity attached to their runtime. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Rules by Theme\n\n| Theme | Rules | What they require |\n| :--- | :--- | :--- |\n| Table layout | R1 to R4 | Partition on the most-filtered date column (daily by default), cluster on up to four columns in filter order, require a partition filter, expire raw event partitions after 400 days |\n| Scan guardrails | R5 to R7 | A maximum bytes billed value on scheduled and dashboard queries, daily query quotas per project and per user, a weekly pruning check over the last 7 days of jobs |\n| Access control | R8 to R11 | Group grants at dataset level, policy tags on `user_id`, `ip_address`, and `email`, row-level policies on `tenant_id`, no service account keys |\n| Attribution | R12 | `team`, `env`, and `data_domain` labels on datasets and query jobs |\n\n## Retirement Plan for the Legacy Table\n\n1. Backfill history into the partitioned table.\n2. Repoint dashboards to a compatibility view over the new table. Every query now has to carry a date filter.\n3. Run both tables side by side for 30 days and compare daily row counts.\n4. Stop the nightly load, then delete the legacy table.\n\n## Relationship to the Design Brief\n\nThe [Event Analytics Design Brief Summary](Event%20Analytics%20Design%20Brief%20Summary.md) specifies the partitioned events table from the pipeline side: day partitions on `event_ts`, clustering by tenant and event type, and a 400-day expiry. These notes extend that specification with the rules that govern the table once it exists: who can read which columns, how scans are capped, and how pruning is verified.[^governance-notes] The two sources agree on every setting they both mention.\n\n## Open Items\n\n- Should the pruning check block a deployment, or only report?\n- Does the short-lived `sandbox` dataset need the partition filter rule?\n- Who owns the policy tag taxonomy?\n\n## Where This Source Is Used\n\n- Entity: [BigQuery](../entities/BigQuery.md)\n- Concepts: [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md), [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md)\n- Pattern: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 115.4,
-       "y": 202.64,
-       "z": 99.14
-     },
-     {
-       "id": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "label": "Event Analytics Design Brief Summary",
-       "baseName": "Event Analytics Design Brief Summary",
-       "group": "source",
-       "color": "#78909C",
-       "badge": "Source",
-       "type": "source-summary",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "source/design-brief",
-         "gcp/architecture",
-         "architecture/event-driven"
-       ],
-       "aliases": [],
-       "inDegree": 19,
-       "outDegree": 17,
-       "degree": 36,
-       "pagerank": 1.0,
-       "isOrphan": false,
-       "excerpt": "Distilled from Event Analytics Platform Design Brief, a pre implementation brief written by a cloud platform team.[^design brief] Replace a nightly batch copy with a streaming path so that a product event becomes queryable within a minute, and store events in ...",
-       "markdown": "# Event Analytics Design Brief Summary\n\nDistilled from [Event Analytics Platform Design Brief](../../raw/event-analytics-design-brief.md), a pre-implementation brief written by a cloud platform team.[^design-brief]\n\n## Thesis\n\nReplace a nightly batch copy with a streaming path so that a product event becomes queryable within a minute, and store events in a layout where a query reads only the days it asks for. The brief accepts at-least-once delivery and makes it safe with an idempotency key. It does not try to guarantee exactly-once processing across every hop.[^design-brief]\n\n## Key Takeaways\n\n- **Acknowledge after durability**: The ingest API on [Cloud Run](../entities/Cloud%20Run.md) returns success only after [Pub/Sub](../entities/Cloud%20PubSub.md) has accepted the message. The no-loss goal rests on that ordering.\n- **One topic, two delivery modes**: A push subscription drives a stateless loader. A pull subscription with ordering keys feeds a stateful sessionizer. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n- **Idempotency over exactly-once**: The loader deduplicates on `event_id` with a ledger table in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), and messages that keep failing move to a dead-letter topic after five attempts. See [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Runtime by workload shape**: Stateless, request-driven components run on Cloud Run. The stateful, backlog-scaled sessionizer runs on [GKE Autopilot](../concepts/GKE%20Autopilot.md). See [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md).\n- **Storage that prunes**: The events table in [BigQuery](../entities/BigQuery.md) is partitioned by day, clustered by tenant and event type, and rejects queries that lack a partition filter. See [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md).\n- **No keys anywhere**: Every hop authenticates with an attached or federated identity. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Staged rollout**: A new revision takes 5, 25, 50, then 100 percent of traffic, and traffic returns to the previous revision if an objective is breached. See [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **One trace end to end**: Trace context travels in message attributes from the HTTP request to the warehouse write. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Component Map\n\n| Component | Runtime | Delivery | Why it runs there |\n| :--- | :--- | :--- | :--- |\n| Ingest API | [Cloud Run](../entities/Cloud%20Run.md) | HTTPS in, publish out | Stateless and bursty; scales to zero overnight |\n| Loader | [Cloud Run](../entities/Cloud%20Run.md) | Push subscription | One request per message; scales with delivery rate |\n| Sessionizer | [GKE](../entities/Google%20Kubernetes%20Engine.md) in [Autopilot](../concepts/GKE%20Autopilot.md) mode | Pull subscription with ordering keys | Holds session state in memory; scales on backlog |\n| Event store | [BigQuery](../entities/BigQuery.md) | Storage Write API appends | Day partitions, clustered by tenant and event type |\n| Deduplication ledger | [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | IAM-authenticated SQL connection | Primary key on `event_id` |\n\n## Targets Stated in the Brief\n\n| Goal | Target | Mechanism |\n| :--- | :--- | :--- |\n| Freshness | 95th percentile under 60 seconds from accepted request to queryable row | Streaming delivery and Storage Write API appends |\n| Durability | No loss after a success response | Publish is acknowledged before the API responds |\n| Burst tolerance | 5,000 events per second sustained, 10x bursts for up to 15 minutes | The topic buffers while consumers scale out |\n| Duplicates | At-least-once delivery, duplicates removable by `event_id` | Ledger lookup plus a deduplicating view |\n| Identity | No exported service account keys | Attached and federated identities |\n| Traceability | One trace per event | W3C trace context in message attributes |\n\n## How the Loader Stays Idempotent\n\n1. Look up the message's `event_id` in the ledger. If it is there, acknowledge and stop.\n2. Append the row to BigQuery.\n3. Insert the `event_id` into the ledger.\n4. Return a success status, which acknowledges the message.\n\nA crash between steps 2 and 3 can still leave a duplicate row. The brief accepts that window and points exact-count consumers at a view that keeps one row per `event_id`.[^design-brief]\n\n## Open Questions Carried Forward\n\n- **Connection pressure**: Scale-out of the loader multiplies PostgreSQL connections. The brief caps the instance count and keeps pools small.\n- **Hot ordering keys**: Publish throughput per ordering key is limited, so one very active session could lag. A load test is pending.\n- **Exactly-once delivery**: Would enabling it on the pull subscription remove the need for application-level deduplication in the sessionizer?\n- **BigQuery subscription**: Could a subscription that writes directly to BigQuery replace the loader for the raw table?\n- **Cloud Run worker pools**: Not evaluated. If they meet the sessionizer's state and scaling needs, the runtime decision should be revisited.\n\n## Where This Source Is Used\n\n- Entities: [Cloud Run](../entities/Cloud%20Run.md), [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md), [Cloud PubSub](../entities/Cloud%20PubSub.md), [BigQuery](../entities/BigQuery.md), [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- Companion source: [BigQuery Governance Notes Summary](BigQuery%20Governance%20Notes%20Summary.md) sets the storage rules that this brief assumes.",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -109.19,
-       "y": 186.26,
-       "z": 62.81
-     },
-     {
-       "id": "wiki/sources/index.md",
-       "label": "Source Summaries",
-       "baseName": "index",
-       "group": "anchor",
-       "color": "#EA4335",
-       "badge": "Anchor",
-       "type": "anchor",
-       "status": "stable",
-       "updated": "",
-       "tags": [],
-       "aliases": [],
-       "inDegree": 1,
-       "outDegree": 4,
-       "degree": 5,
-       "pagerank": 0.0188,
-       "isOrphan": false,
-       "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery Governance Notes Summary: Summary of data platform governance notes for BigQuery: partitioning and clustering rules, scan guardrails, access control, and the retirement of a legacy unp...",
-       "markdown": "# Source Summaries\n\nOKF v0.3 subdirectory index for `wiki/sources/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery Governance Notes Summary](BigQuery%20Governance%20Notes%20Summary.md): Summary of data platform governance notes for BigQuery: partitioning and clustering rules, scan guardrails, access control, and the retirement of a legacy unpartitioned batch table.\n- [Event Analytics Design Brief Summary](Event%20Analytics%20Design%20Brief%20Summary.md): Summary of a design brief for a streaming event analytics platform: Cloud Run ingestion, Pub/Sub delivery, an idempotent loader, a stateful sessionizer on GKE Autopilot, and day-partitioned BigQuery storage.\n",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 95.2,
-       "y": 47.41,
-       "z": -9.67
-     },
-     {
-       "id": "wiki/entities/BigQuery.md",
-       "label": "BigQuery",
-       "baseName": "BigQuery",
-       "group": "entity",
-       "color": "#4285F4",
-       "badge": "Entity",
-       "type": "entity",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/analytics",
-         "gcp/bigquery",
-         "entity/product"
-       ],
-       "aliases": [],
-       "inDegree": 17,
-       "outDegree": 12,
-       "degree": 29,
-       "pagerank": 0.9249,
-       "isOrphan": false,
-       "excerpt": "BigQuery is Google Cloud's fully managed data platform for analytics. Its serverless architecture lets you query data with SQL without managing infrastructure, and its compute and storage layers are separate, so each can allocate resources without affecting th...",
-       "markdown": "# BigQuery\n\n**BigQuery** is Google Cloud's fully managed data platform for analytics. Its serverless architecture lets you query data with SQL without managing infrastructure, and its compute and storage layers are separate, so each can allocate resources without affecting the other.[^bq-overview]\n\n## Key Capabilities\n\n- **Partitioned tables**: A table can be divided into partitions by a time-unit column, by ingestion time, or by an integer range. When a query filters on the partitioning column, BigQuery scans the matching partitions and skips the rest, a process called pruning.[^bq-partitioned-tables]\n- **Clustered tables**: Data is sorted in storage blocks by up to four clustering columns, so queries that filter or aggregate on those columns scan only the relevant blocks. The order of the columns matters.[^bq-clustered-tables]\n- **Streaming ingestion**: The Storage Write API appends rows over a streaming connection. Its default stream gives at-least-once semantics, and application-created streams add exactly-once writes through stream offsets.[^bq-write-api]\n- **Job metadata as data**: The `INFORMATION_SCHEMA.JOBS` view returns one row per job, including the submitting user and the bytes processed, and keeps 180 days of history.[^bq-jobs-view]\n- **Access control with IAM**: Roles can be granted on projects, datasets, tables, and views.[^bq-access-control]\n\n## Role in the Reference Architecture\n\nBigQuery is the analytical store in the design brief and the subject of the governance notes. The settings below come from those two sources.[^design-brief][^governance-notes]\n\n| Decision | Setting | Stated in |\n| :--- | :--- | :--- |\n| Partitioning | Daily, on `event_ts` | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Clustering | `tenant_id`, then `event_type` | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Ingestion | Storage Write API appends from the loader | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Partition filter | Required on every partitioned table in the `analytics` dataset | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n| Retention | Raw event partitions expire after 400 days | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n| Verification | Weekly pruning check over the last 7 days of jobs | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n\nThree notes build on this table layout. [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) explains it, [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) enforces it, and [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures whether queries benefit from it. The table it replaces is described in [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md).\n\n## Operating Notes\n\n- **Expect duplicates upstream**: Delivery into the events table is at-least-once. Consumers that need exact counts read through a view that keeps one row per `event_id`.[^design-brief] See [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Grant to groups, write as services**: Analysts read through group grants at dataset level, and only pipeline service accounts can write.[^governance-notes]\n- **Protect personal columns**: The governance notes put policy tags on user-level columns and row-level policies on tenant-facing reports.[^governance-notes]\n- **Label for attribution**: Datasets and query jobs carry `team`, `env`, and `data_domain` labels, so the job history can be grouped by owner.[^governance-notes]\n- **Know the upstream path**: Events reach BigQuery from [Pub/Sub](Cloud%20PubSub.md) through a loader on [Cloud Run](Cloud%20Run.md). See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n\n## Related Notes\n\n- Concepts: [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md), [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md)\n- Pattern: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- Sources: [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md), [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -334.22,
-       "y": -118.98,
-       "z": -40.75
-     },
-     {
-       "id": "wiki/entities/Cloud PubSub.md",
-       "label": "Cloud PubSub",
-       "baseName": "Cloud PubSub",
-       "group": "entity",
-       "color": "#4285F4",
-       "badge": "Entity",
-       "type": "entity",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/messaging",
-         "architecture/event-driven",
-         "entity/product"
-       ],
-       "aliases": [],
-       "inDegree": 14,
-       "outDegree": 10,
-       "degree": 24,
-       "pagerank": 0.6799,
-       "isOrphan": false,
-       "excerpt": "Pub/Sub is Google Cloud's asynchronous messaging service. It decouples the services that produce messages from the services that process them: publishers send messages to a topic, and subscribers receive them through subscriptions.[^pubsub overview] The produc...",
-       "markdown": "# Cloud PubSub\n\n**Pub/Sub** is Google Cloud's asynchronous messaging service. It decouples the services that produce messages from the services that process them: publishers send messages to a topic, and subscribers receive them through subscriptions.[^pubsub-overview] The product name is written Pub/Sub. This note is titled `Cloud PubSub` only because a file name cannot contain a slash.\n\n## Delivery Model\n\nA subscription's type decides how messages reach the consumer.[^pubsub-subscriptions]\n\n| Subscription type | How messages arrive | Consumer in the design brief |\n| :--- | :--- | :--- |\n| Push | Pub/Sub sends each message as an HTTPS request to a configured endpoint | Loader on [Cloud Run](Cloud%20Run.md) |\n| Pull | The subscriber client requests messages from Pub/Sub | Sessionizer on [GKE](Google%20Kubernetes%20Engine.md) |\n| Export | Pub/Sub writes messages directly to a destination such as a [BigQuery](BigQuery.md) table | Considered, not adopted |\n\nWith push delivery, the endpoint acknowledges a message by returning an HTTP success status. Any other response tells Pub/Sub to send the message again.[^pubsub-push]\n\n## Key Capabilities\n\n- **At-least-once by default**: Every subscription type delivers each message at least once, with no ordering guarantee unless you enable one. Consumers have to tolerate duplicates.[^pubsub-subscriptions]\n- **Ordering keys**: When ordering is enabled on a subscription, messages that share an ordering key and are published in the same region arrive in the order they were published. Publish throughput per ordering key is limited.[^pubsub-ordering]\n- **Dead-letter topics**: After a configured maximum number of delivery attempts (between 5 and 100), Pub/Sub forwards the message to a separate topic. The count is approximate, so treat it as a threshold and not an exact promise.[^pubsub-dead-letter]\n- **Exactly-once delivery**: Pull subscriptions can enable exactly-once delivery within a cloud region. Push and export subscriptions do not support it.[^pubsub-exactly-once]\n- **Replay**: Seeking a subscription to a snapshot or a timestamp replays previously acknowledged messages or purges a backlog in bulk.[^pubsub-replay]\n\n## Role in the Reference Architecture\n\nIn the design brief, Pub/Sub is the durable buffer between the ingest API and its consumers.[^design-brief]\n\n- **One topic, two subscriptions**: `events-raw` feeds a push subscription for the loader and a pull subscription, ordered by session ID, for the sessionizer.\n- **Success means published**: The ingest API returns a success status only after the publish call is acknowledged. The no-loss goal rests on this.\n- **Five attempts, then aside**: Both subscriptions forward a message to a dead-letter topic after five failed deliveries, and a separate subscription keeps those messages for inspection and replay.\n- **Trace context in attributes**: The publisher copies W3C trace context into message attributes so consumers can continue the trace. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\nThe trade-offs between push and pull are covered in [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md). The consumer-side contract is covered in [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n\n## Operating Notes\n\n- **Design for redelivery first**: The brief relies on an idempotency key and leaves exactly-once delivery as an open question for the pull subscription.[^design-brief]\n- **Keep ordering keys fine-grained**: A key that carries too much traffic becomes a bottleneck. The brief flags hot keys as a risk that needs a load test.[^design-brief]\n- **Watch the dead-letter topic**: Messages that land there are the ones the pipeline could not process. See [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md).\n- **Publish and subscribe without keys**: Publishers and subscribers authenticate with runtime identities. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Related Notes\n\n- Concept: [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md)\n- Pattern: [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -221.13,
-       "y": -215.03,
-       "z": 79.55
-     },
-     {
-       "id": "wiki/entities/Cloud Run.md",
-       "label": "Cloud Run",
-       "baseName": "Cloud Run",
-       "group": "entity",
-       "color": "#4285F4",
-       "badge": "Entity",
-       "type": "entity",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/compute",
-         "gcp/serverless",
-         "entity/product"
-       ],
-       "aliases": [],
-       "inDegree": 16,
-       "outDegree": 14,
-       "degree": 30,
-       "pagerank": 0.8023,
-       "isOrphan": false,
-       "excerpt": "Cloud Run is a managed compute platform that runs containers without requiring you to create a cluster or manage infrastructure. The resource types this vault refers to are services , which respond to HTTP requests and events, and jobs , which run tasks to com...",
-       "markdown": "# Cloud Run\n\n**Cloud Run** is a managed compute platform that runs containers without requiring you to create a cluster or manage infrastructure. The resource types this vault refers to are *services*, which respond to HTTP requests and events, and *jobs*, which run tasks to completion. Cloud Run also offers worker pools for always-on, pull-based background work.[^run-overview]\n\n## Key Capabilities\n\n- **Request-driven autoscaling**: A service adds container instances as load rises and removes them as it falls, down to zero when the service is idle. Minimum and maximum instance limits bound that range.[^run-autoscaling]\n- **Concurrency per instance**: One instance can serve many requests at the same time. The limit is configurable up to 1,000 concurrent requests per instance.[^run-concurrency]\n- **Revisions and traffic control**: You choose which revisions receive traffic and in what percentages. That one mechanism covers gradual rollouts, traffic splits, and rollbacks.[^run-rollouts]\n- **Per-service identity**: Each service runs as a service account. Client libraries fetch short-lived access tokens for it from the instance metadata server, so no key file ships with the container.[^run-identity]\n- **Event delivery over HTTP**: A Pub/Sub push subscription can call a Cloud Run service directly, which turns an ordinary HTTP handler into an event consumer.[^run-pubsub]\n\n## Role in the Reference Architecture\n\nIn the event analytics design brief, two of the three components run on Cloud Run.[^design-brief]\n\n| Component | Trigger | Scales with | Related pattern |\n| :--- | :--- | :--- | :--- |\n| Ingest API | HTTPS requests from clients | Request concurrency | [Canary rollout](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Loader | Push delivery from [Pub/Sub](Cloud%20PubSub.md) | Delivery rate | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n\nThe brief keeps two ingest instances warm during business hours and lets the service scale to zero overnight. The third component, a stateful sessionizer, runs on [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md) instead. The brief's rule is to start on Cloud Run and move a component only when it needs something Cloud Run does not offer for that workload shape. [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) generalizes that rule.\n\n## Operating Notes\n\n- **Keep services stateless**: Idle instances can be removed at any time, so anything that must survive belongs in an external store such as [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](BigQuery.md).\n- **Protect downstream limits**: Fast scale-out multiplies database connections. The brief caps the loader's maximum instance count and keeps a small connection pool per instance.[^design-brief]\n- **Acknowledge after the work is durable**: For push delivery, the HTTP status is the acknowledgement. Return success only once the write has succeeded. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n- **Roll out in steps**: The brief moves traffic to a new revision at 5, 25, 50, and 100 percent, with a hold at each step.[^design-brief] See [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Continue the trace**: Pass the incoming trace context on every outbound call. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n- **Stay keyless**: The attached service identity is one case of the model described in [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Related Notes\n\n- Concept: [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -170.31,
-       "y": -189.6,
-       "z": 124.25
-     },
-     {
-       "id": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "label": "Cloud SQL for PostgreSQL",
-       "baseName": "Cloud SQL for PostgreSQL",
-       "group": "entity",
-       "color": "#4285F4",
-       "badge": "Entity",
-       "type": "entity",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/databases",
-         "gcp/postgresql",
-         "entity/product"
-       ],
-       "aliases": [],
-       "inDegree": 14,
-       "outDegree": 9,
-       "degree": 23,
-       "pagerank": 0.6636,
-       "isOrphan": false,
-       "excerpt": "Cloud SQL for PostgreSQL is Cloud SQL, Google Cloud's fully managed relational database service, running the PostgreSQL database engine. The service takes over database administration tasks, and applications connect with standard PostgreSQL clients.[^sql overv...",
-       "markdown": "# Cloud SQL for PostgreSQL\n\n**Cloud SQL for PostgreSQL** is Cloud SQL, Google Cloud's fully managed relational database service, running the PostgreSQL database engine. The service takes over database administration tasks, and applications connect with standard PostgreSQL clients.[^sql-overview]\n\n## Key Capabilities\n\n- **High availability**: An instance configured for high availability is a regional instance with a primary and a standby in two zones. Every write is replicated synchronously to disks in both zones before the transaction is reported as committed.[^sql-ha]\n- **IAM database authentication**: A user or service account can sign in with an IAM access token in place of a database password.[^sql-iam-auth]\n- **Authorized, encrypted connections**: The Cloud SQL Auth Proxy uses IAM permissions to decide who can connect and encrypts the connection, with no need for authorized networks or manual SSL configuration.[^sql-auth-proxy]\n- **Documented paths from both runtimes**: Cloud Run and GKE each have a supported way to connect.[^sql-connect-run][^sql-connect-gke]\n\n## Role in the Reference Architecture\n\nIn the design brief, Cloud SQL for PostgreSQL holds the `processed_events` ledger that makes the loader idempotent. The ledger has a primary key on `event_id`.[^design-brief]\n\n| Step | Loader action | Effect |\n| :--- | :--- | :--- |\n| 1 | Look up the message's `event_id` in the ledger | If present, acknowledge and stop |\n| 2 | Append the row to [BigQuery](BigQuery.md) | The event becomes queryable |\n| 3 | Insert the `event_id` into the ledger | Later redeliveries are recognized |\n| 4 | Return success to [Pub/Sub](Cloud%20PubSub.md) | The message is acknowledged |\n\nA crash between steps 2 and 3 can leave a duplicate row. The brief accepts that window and handles it with a deduplicating view. [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) describes the general pattern.\n\nThe loader signs in with IAM database authentication, so the path from [Cloud Run](Cloud%20Run.md) to the database holds no stored password and no key file.[^design-brief] See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Operating Notes\n\n- **Respect connection limits**: Cloud SQL limits the number of concurrent connections, and every connection uses resources on both sides. Compute that scales out quickly can hit the limit, so the brief caps the loader's instance count and keeps a small pool per instance.[^sql-connections][^design-brief]\n- **Connect from GKE with a sidecar**: On [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md), the recommended setup runs the Auth Proxy as a sidecar container in the application's pod and supplies its identity through workload identity, not a key file.[^sql-connect-gke]\n- **Keep analytics elsewhere**: The ledger serves small, transactional lookups. Analytical queries over events belong in [BigQuery](BigQuery.md).\n\n## Related Notes\n\n- Pattern: [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- Concept: [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -221.15,
-       "y": -232.11,
-       "z": -41.1
-     },
-     {
-       "id": "wiki/entities/Google Kubernetes Engine.md",
-       "label": "Google Kubernetes Engine",
-       "baseName": "Google Kubernetes Engine",
-       "group": "entity",
-       "color": "#4285F4",
-       "badge": "Entity",
-       "type": "entity",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/compute",
-         "gcp/kubernetes",
-         "entity/product"
-       ],
-       "aliases": [],
-       "inDegree": 10,
-       "outDegree": 12,
-       "degree": 22,
-       "pagerank": 0.4704,
-       "isOrphan": false,
-       "excerpt": "Google Kubernetes Engine (GKE) is Google Cloud's managed Kubernetes service. Google operates the cluster control plane, and you deploy workloads through the standard Kubernetes API.[^gke overview] Aspect Autopilot Standard : : : Node management Google provisio...",
-       "markdown": "# Google Kubernetes Engine\n\n**Google Kubernetes Engine (GKE)** is Google Cloud's managed Kubernetes service. Google operates the cluster control plane, and you deploy workloads through the standard Kubernetes API.[^gke-overview]\n\n## Modes of Operation\n\n| Aspect | Autopilot | Standard |\n| :--- | :--- | :--- |\n| Node management | Google provisions, scales, and upgrades nodes | You create and manage node pools |\n| What you configure | Pod specifications and resource requests | Pods, plus node machine types and scaling |\n| Baseline configuration | Google's best practices applied by default | Chosen by the cluster operator |\n| Typical fit | Teams that want Kubernetes APIs without node operations | Workloads that need manual control of nodes |\n\nAutopilot is the recommended way to use GKE.[^gke-autopilot] The mode is covered in depth in [GKE Autopilot](../concepts/GKE%20Autopilot.md).\n\n## Key Capabilities\n\n- **Managed upgrades**: A cluster enrolls in a release channel (Rapid, Regular, Stable, or Extended) and receives Kubernetes versions at the pace that channel defines.[^gke-release-channels]\n- **Autoscaling on workload signals**: Horizontal Pod autoscaling changes the replica count in response to CPU, memory, custom metrics, or external metrics such as the backlog of a message subscription.[^gke-hpa]\n- **Keyless workload identity**: Workload Identity Federation for GKE lets IAM policies grant Kubernetes workloads access to Google Cloud APIs without service account key files. It applies the model in [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) to pods inside a cluster.[^gke-workload-identity]\n- **Full Kubernetes surface**: Deployments, StatefulSets, Jobs, and custom resources work as they do on any Kubernetes cluster.[^gke-overview]\n\n## Role in the Reference Architecture\n\nThe design brief runs one component on GKE: the sessionizer, deployed to an Autopilot cluster.[^design-brief] Three properties moved it off [Cloud Run](Cloud%20Run.md):\n\n1. It holds open sessions in memory between messages.\n2. It keeps a long-lived streaming pull connection to [Pub/Sub](Cloud%20PubSub.md) and does not receive one HTTP request per message.\n3. It scales on subscription backlog, not on request rate.\n\nThe brief also records an open question: Cloud Run worker pools were not evaluated, and the decision should be revisited if they meet the same needs.[^design-brief] [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) compares the two runtimes criterion by criterion.\n\n## Operating Notes\n\n- **Size from measurements**: In Autopilot mode you configure resource requests, not nodes, so requests that match real usage matter more than they do when spare node capacity hides a bad estimate.\n- **Shut down cleanly**: On a termination signal, a pull subscriber should stop receiving, finish in-flight messages, and acknowledge them. Anything left unacknowledged is delivered again. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) and [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Reach databases without keys**: Pods connect to [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md) with their workload identity.\n- **Continue the trace**: Pull consumers read trace context from message attributes. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Related Notes\n\n- Concepts: [GKE Autopilot](../concepts/GKE%20Autopilot.md), [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -380.66,
-       "y": -120.0,
-       "z": 86.91
-     },
-     {
-       "id": "wiki/entities/index.md",
-       "label": "Entities",
-       "baseName": "index",
-       "group": "anchor",
-       "color": "#EA4335",
-       "badge": "Anchor",
-       "type": "anchor",
-       "status": "stable",
-       "updated": "",
-       "tags": [],
-       "aliases": [],
-       "inDegree": 1,
-       "outDegree": 7,
-       "degree": 8,
-       "pagerank": 0.0188,
-       "isOrphan": false,
-       "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery: Google Cloud's fully managed, serverless data platform for SQL analytics, with partitioned and clustered tables, streaming ingestion, and queryable job metadata. Cloud PubSub: Pub/Sub...",
-       "markdown": "# Entities\n\nOKF v0.3 subdirectory index for `wiki/entities/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery](BigQuery.md): Google Cloud's fully managed, serverless data platform for SQL analytics, with partitioned and clustered tables, streaming ingestion, and queryable job metadata.\n- [Cloud PubSub](Cloud%20PubSub.md): Pub/Sub, Google Cloud's asynchronous messaging service that decouples event producers from consumers through topics and push, pull, or export subscriptions.\n- [Cloud Run](Cloud%20Run.md): Google Cloud's managed platform for running containers as request-driven services and run-to-completion jobs without managing servers or clusters.\n- [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md): Google Cloud's fully managed PostgreSQL service, used in this vault as the transactional store behind an idempotent event consumer.\n- [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md): Google Cloud's managed Kubernetes service, offered in Autopilot and Standard modes, for workloads that need the full Kubernetes API.\n",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 119.98,
-       "y": 40.79,
-       "z": -128.34
-     },
-     {
-       "id": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "label": "BigQuery Partition Pruning Check",
-       "baseName": "BigQuery Partition Pruning Check",
-       "group": "concept",
-       "color": "#34A853",
-       "badge": "Concept",
-       "type": "Attested Computation",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/data",
-         "okf/attested-computation",
-         "observability/query-audit"
-       ],
-       "aliases": [],
-       "inDegree": 9,
-       "outDegree": 7,
-       "degree": 16,
-       "pagerank": 0.4797,
-       "isOrphan": false,
-       "excerpt": "This Attested Computation turns the design rules in BigQuery Partitioning and Clustering into evidence. For each recent single table query against a partitioned table, it compares the bytes the query processed with the logical size of the table it read. A near...",
-       "markdown": "# BigQuery Partition Pruning Check\n\nThis Attested Computation turns the design rules in [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md) into evidence. For each recent single-table query against a partitioned table, it compares the bytes the query processed with the logical size of the table it read. A `scan_ratio` near 1.0 means the query read about as much data as the table holds, so its partition filter, if it had one, pruned almost nothing.[^bq-jobs-view][^bq-table-storage]\n\n## Parameters\n\n| Name | Type | Meaning |\n| :--- | :--- | :--- |\n| `lookback_days` | integer | Trailing window of finished query jobs to audit, counted back from the time of the run. The JOBS view keeps 180 days of history. |\n\nThe weekly check in the [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) corresponds to `lookback_days = 7`; a longer window turns the same output into a trend line.[^bq-jobs-view]\n\n## Receipt and Attestation\n\n- **Executor**: The SQL in the Computation section runs as a BigQuery query job, and the receipt for the run is that job's `job_id` and `total_bytes_billed`.\n- **Attester**: `INFORMATION_SCHEMA.JOBS` records every job in the project, including its query text, final state, and bytes billed. A consumer checks a receipt by looking up its `job_id` in the view and comparing the recorded values. A receipt that does not match is not attested.[^bq-jobs-view]\n- **Permissions**: Reading every user's jobs requires `bigquery.jobs.listAll`, and reading `TABLE_STORAGE` requires table metadata access through `bigquery.tables.get` and `bigquery.tables.list`.[^bq-jobs-view][^bq-table-storage]\n\n## Reading the Results\n\n- **Ratio Near or Above 1.0**: The query read roughly the whole table. Check its filter on the partitioning column first: a filter whose value comes from a subquery, or that mixes in other columns, does not prune.[^bq-query-partitions]\n- **Low Ratio**: Not proof of pruning. BigQuery also reads only the columns a query references, so a narrow query over every partition can still look small. Confirm with the query plan.\n- **Repeat Offenders**: Group the output by `user_email` or `table_path` to find dashboards and scheduled queries that need a constant date filter, then make the filter mandatory with the [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md).\n- **Out of Scope**: Unpartitioned tables such as the [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) never appear, because there is nothing to prune. Neither do queries that join several tables, since their bytes cannot be attributed to one table.\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md)\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n\n# Computation\n\n`​``sql\n-- Rank recent single-table SELECT jobs on partitioned tables by the share of\n-- each table's logical bytes they processed. Replace region-us with the\n-- region that holds your datasets.\nWITH recent_jobs AS (\n  SELECT\n    job_id,\n    user_email,\n    creation_time,\n    total_bytes_processed,\n    total_bytes_billed,\n    referenced_tables[SAFE_OFFSET(0)] AS ref\n  FROM `region-us`.INFORMATION_SCHEMA.JOBS\n  WHERE creation_time >= TIMESTAMP_SUB(CURRENT_TIMESTAMP(), INTERVAL @lookback_days DAY)\n    AND job_type = 'QUERY'\n    AND statement_type = 'SELECT'\n    AND state = 'DONE'\n    AND error_result IS NULL\n    AND cache_hit IS NOT TRUE\n    AND ARRAY_LENGTH(referenced_tables) = 1\n),\npartitioned_tables AS (\n  SELECT\n    project_id,\n    table_schema,\n    table_name,\n    total_partitions,\n    total_logical_bytes\n  FROM `region-us`.INFORMATION_SCHEMA.TABLE_STORAGE\n  WHERE deleted IS NOT TRUE\n    AND total_partitions > 0\n    AND total_logical_bytes > 0\n)\nSELECT\n  j.job_id,\n  j.user_email,\n  j.creation_time,\n  FORMAT('%s.%s.%s', t.project_id, t.table_schema, t.table_name) AS table_path,\n  t.total_partitions,\n  j.total_bytes_processed,\n  j.total_bytes_billed,\n  t.total_logical_bytes,\n  ROUND(SAFE_DIVIDE(j.total_bytes_processed, t.total_logical_bytes), 3) AS scan_ratio\nFROM recent_jobs AS j\nJOIN partitioned_tables AS t\n  ON t.project_id = j.ref.project_id\n  AND t.table_schema = j.ref.dataset_id\n  AND t.table_name = j.ref.table_id\nORDER BY scan_ratio DESC, j.total_bytes_billed DESC\nLIMIT 50;\n`​``",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 182.12,
-       "y": -240.98,
-       "z": -75.46
-     },
-     {
-       "id": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "label": "BigQuery Partitioning and Clustering",
-       "baseName": "BigQuery Partitioning and Clustering",
-       "group": "concept",
-       "color": "#34A853",
-       "badge": "Concept",
-       "type": "concept",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/data",
-         "architecture/analytics",
-         "bigquery/storage-layout"
-       ],
-       "aliases": [],
-       "inDegree": 10,
-       "outDegree": 8,
-       "degree": 18,
-       "pagerank": 0.5189,
-       "isOrphan": false,
-       "excerpt": "Partitioning divides a BigQuery table into segments by a time unit column, ingestion time, or an integer range. Clustering sorts the storage blocks inside each segment by the values of up to four columns. Together they let BigQuery skip data that a query canno...",
-       "markdown": "# BigQuery Partitioning and Clustering\n\nPartitioning divides a [BigQuery](../entities/BigQuery.md) table into segments by a time-unit column, ingestion time, or an integer range. Clustering sorts the storage blocks inside each segment by the values of up to four columns. Together they let BigQuery skip data that a query cannot need, which cuts bytes processed and latency for the filtered reads that dominate analytical workloads.[^bq-partitioned-tables][^bq-clustered-tables]\n\nThis note **extends** [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md) into the storage tier: the services and jobs described there write the events, and this layout decides how cheaply those events can be read back. It **corroborates** the [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md), because requiring a partition filter only pays off when tables are partitioned on the column that queries actually filter. It also **supersedes** the [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md), the full-scan layout it replaced.\n\n## Design Invariants\n\n- **Partition on Event Time**: Partition append-heavy event tables on the event `TIMESTAMP` or `DATE` column, usually by day, so date-bounded queries read only the partitions in range.[^bq-partitioned-tables]\n- **Filter with Constant Expressions**: Partitions are pruned only when the filter on the partitioning column is a constant expression. A filter whose value comes from table data, such as a subquery, forces a scan of every partition. Keep other columns out of the partition filter expression as well.[^bq-query-partitions]\n- **Require Partition Filters**: Set `require_partition_filter = TRUE` on large tables so a query without a usable filter on the partitioning column fails instead of scanning the full history.[^bq-create-partitions]\n- **Expire Old Partitions**: Set `partition_expiration_days` so partitions past their retention period are dropped automatically rather than removed with large `DELETE` statements.[^bq-create-partitions]\n- **Order Clustering Columns Deliberately**: Column order sets the sort precedence. A query that filters on the first clustering column, or on the first and second together, benefits most, while a filter on only a later column benefits less.[^bq-clustered-tables]\n- **Treat Estimates as Upper Bounds**: A dry run reflects partition pruning before execution, but block pruning from clustering is known only after the query runs. Measure the real effect with [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md).[^bq-clustered-tables]\n\n## Reference Table Definition\n\nThis is the layout that the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) specifies for `analytics.events`: daily partitions on `event_ts`, clustering by tenant and then event type, a mandatory partition filter, and a 400-day partition expiry.\n\n`​``sql\nCREATE TABLE analytics.events\n(\n  event_id   STRING    NOT NULL,\n  event_ts   TIMESTAMP NOT NULL,\n  tenant_id  STRING    NOT NULL,\n  event_type STRING    NOT NULL,\n  session_id STRING,\n  payload    JSON\n)\nPARTITION BY DATE(event_ts)\nCLUSTER BY tenant_id, event_type\nOPTIONS (\n  require_partition_filter = TRUE,\n  partition_expiration_days = 400\n);\n`​``\n\nA query that filters on `event_ts >= TIMESTAMP('[..]')` and `tenant_id = 'tenant-042'` reads only the partitions from November 1 onward and, within them, mostly the blocks that hold that tenant.\n\n## Choosing Between the Two\n\n| Need | Partitioning | Clustering |\n| :--- | :--- | :--- |\n| Accurate bytes estimate before the query runs | Yes, from a dry run | No, known only after execution |\n| Lifecycle by date, such as expiration or overwriting one day | Yes | No |\n| Filters on high-cardinality columns | Poor fit | Strong fit |\n| Several filter columns at once | One partitioning column | Up to four columns |\n| Small amount of data per partition, roughly under 10 GB | Avoid finer partitions | Preferred |\n\nLarge event tables often combine both: daily partitions on event time for lifecycle and pruning, and clustering on the tenant and event type keys that dashboards filter.[^bq-partitioned-tables]\n\n## Related Notes\n\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) (deprecated predecessor)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 121.95,
-       "y": 27.96,
-       "z": 54.13
-     },
-     {
-       "id": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "label": "Cloud Run Serverless Containers",
-       "baseName": "Cloud Run Serverless Containers",
-       "group": "concept",
-       "color": "#34A853",
-       "badge": "Concept",
-       "type": "concept",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/compute",
-         "architecture/serverless",
-         "architecture/containers"
-       ],
-       "aliases": [],
-       "inDegree": 10,
-       "outDegree": 12,
-       "degree": 22,
-       "pagerank": 0.4524,
-       "isOrphan": false,
-       "excerpt": "Cloud Run runs a container image in one of two shapes. A service answers HTTP, gRPC, WebSocket, and event push requests on a managed HTTPS endpoint. A job runs one or more tasks to completion and then exits. Google Cloud provisions the instances, terminates TL...",
-       "markdown": "# Cloud Run Serverless Containers\n\n[Cloud Run](../entities/Cloud%20Run.md) runs a container image in one of two shapes. A **service** answers HTTP, gRPC, WebSocket, and event-push requests on a managed HTTPS endpoint. A **job** runs one or more tasks to completion and then exits. Google Cloud provisions the instances, terminates TLS, and scales capacity, so there are no clusters, node pools, or load balancers to operate.[^run-overview]\n\n## Request Flow\n\n`​``mermaid\nflowchart LR\n  Client[\"Client or webhook\"] --> Endpoint[\"HTTPS endpoint\"]\n  Endpoint -->|\"stable share\"| Stable[\"Revision 12 (stable)\"]\n  Endpoint -->|\"canary share\"| Canary[\"Revision 13 (canary)\"]\n  Stable --> Topic[\"Pub/Sub topic\"]\n  Canary --> Topic\n  Scheduler[\"Cloud Scheduler\"] --> Job[\"Cloud Run job\"]\n  Job --> Warehouse[(\"BigQuery\")]\n`​``\n\n## Key Architectural Properties\n\n- **Container Contract**: A service container listens on the port named in the `PORT` environment variable. Its writable file system lives in memory and disappears with the instance, so durable state belongs in a managed store.[^run-contract]\n- **Request-Driven Autoscaling**: Cloud Run adds instances as request concurrency and CPU utilization climb, and removes them as traffic falls, down to zero unless minimum instances are set. Minimum instances trade idle capacity for fewer cold starts.[^run-autoscaling]\n- **Bounded Fan-Out**: A maximum instance count caps how far a revision scales, which protects downstream systems with fixed connection budgets such as [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).[^run-max-instances]\n- **Concurrency per Instance**: One instance serves many requests at once, up to 1,000. Lower the limit for CPU-heavy or non-thread-safe code and raise it for I/O-bound handlers.[^run-concurrency]\n- **Immutable Revisions**: Every deployment creates a new revision. Traffic can be split across revisions by percentage, sent to a tagged revision for testing, or moved back to a known-good revision in one step, which is the basis of [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).[^run-traffic]\n- **Jobs for Batch Work**: Jobs run parallel tasks to completion, so scheduled exports and backfills can reuse the service's container image and identity model.[^run-jobs]\n- **Keyless Service Identity**: Each service or job runs as an IAM service account, and client libraries fetch short-lived tokens from the metadata server. Give every service its own least-privilege account and keep JSON keys out of the image, as described in [Workload Identity Federation](Workload%20Identity%20Federation.md).[^run-identity]\n\n## When to Use It\n\n- **Good Fit**: Stateless APIs, webhook receivers, push handlers for [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md), and scheduled batch jobs whose state lives in [BigQuery](../entities/BigQuery.md), [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), or another managed store.\n- **Poor Fit**: Workloads that need the Kubernetes API, custom operators, DaemonSets, or StatefulSets with persistent volumes. Run those on [GKE Autopilot](GKE%20Autopilot.md), and settle borderline cases with the [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md).\n- **Downstream Storage**: Rows that services and jobs write should land in tables designed with [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md), so analytical reads stay bounded as history grows.\n\n## Related Notes\n\n- [Cloud Run](../entities/Cloud%20Run.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md)\n- [Workload Identity Federation](Workload%20Identity%20Federation.md)\n- [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md)\n- [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 27.93,
-       "y": -107.57,
-       "z": -18.98
-     },
-     {
-       "id": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "label": "Event-Driven PubSub Pipelines",
-       "baseName": "Event-Driven PubSub Pipelines",
-       "group": "concept",
-       "color": "#34A853",
-       "badge": "Concept",
-       "type": "concept",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/messaging",
-         "architecture/event-driven",
-         "reliability/backpressure"
-       ],
-       "aliases": [],
-       "inDegree": 14,
-       "outDegree": 10,
-       "degree": 24,
-       "pagerank": 0.6468,
-       "isOrphan": false,
-       "excerpt": "An event driven pipeline puts a Pub/Sub topic between the services that produce events and the services that act on them. Producers publish and move on. Each subscription attached to the topic receives the topic's messages and lets its consumer work at its own...",
-       "markdown": "# Event-Driven PubSub Pipelines\n\nAn event-driven pipeline puts a [Pub/Sub](../entities/Cloud%20PubSub.md) topic between the services that produce events and the services that act on them. Producers publish and move on. Each subscription attached to the topic receives the topic's messages and lets its consumer work at its own pace, so a slow or failing consumer holds back neither ingestion nor the other subscriptions.[^pubsub-overview]\n\n## Pipeline Shape\n\nThe diagram follows the pipeline in the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md): one topic, a push subscription for a stateless loader, and an ordered pull subscription for a stateful sessionizer.\n\n`​``mermaid\nflowchart LR\n  Ingest[\"Ingest API (Cloud Run)\"] -->|\"publish, ordering key = session ID\"| Topic[\"events-raw topic\"]\n  Topic --> PushSub[\"loader-push subscription\"]\n  Topic --> PullSub[\"sessionizer-pull subscription (ordered)\"]\n  PushSub -->|\"HTTPS POST with OIDC token\"| Loader[\"Loader (Cloud Run)\"]\n  PullSub -->|\"streaming pull with flow control\"| Sessionizer[\"Sessionizer (GKE Autopilot)\"]\n  Loader --> Events[(\"BigQuery analytics.events\")]\n  Sessionizer --> Sessions[(\"BigQuery analytics.sessions\")]\n  PushSub -.->|\"after 5 failed deliveries\"| Dead[\"events-dead-letter topic\"]\n  PullSub -.-> Dead\n`​``\n\n## Pull Versus Push Delivery\n\n| Aspect | Pull subscription | Push subscription |\n| :--- | :--- | :--- |\n| Who starts delivery | The subscriber client requests messages | Pub/Sub sends an HTTPS POST to an endpoint |\n| Flow control | The client caps outstanding messages and bytes | Pub/Sub grows or shrinks a push window based on endpoint success |\n| Acknowledgement | Explicit ack, with deadlines extended by the client library | A successful HTTP response acknowledges the message |\n| Exactly-once delivery | Supported, including StreamingPull | Not supported |\n| Typical consumer | Long-running workers on [GKE Autopilot](GKE%20Autopilot.md) | Request-driven handlers on [Cloud Run](Cloud%20Run%20Serverless%20Containers.md) |\n\n- **Choose Pull** when consumers need high throughput, exactly-once delivery, or tight control over how much work is in flight.[^pubsub-pull][^pubsub-exactly-once]\n- **Choose Push** when the consumer is an HTTPS service that should scale with message volume. Keep the endpoint private and have the subscription attach a Google-signed OpenID Connect token for a dedicated service account that holds only the invoker role.[^pubsub-push][^pubsub-push-auth]\n- **Skip the Consumer** when messages only need to land in [BigQuery](../entities/BigQuery.md): a BigQuery subscription writes messages to an existing table as they arrive, with no subscriber code to run.[^pubsub-bigquery]\n\n## Ordering Keys\n\nMessages that share an ordering key, such as a session or account ID, arrive in publish order when they are published in the same region and the subscription has message ordering enabled. Plan for the trade-offs:[^pubsub-ordering]\n\n- **Throughput per Key**: Publishing on any single ordering key is limited to 1 MBps, so prefer high-cardinality keys over one global key.\n- **Ordering Is per Subscription**: Only subscriptions with ordering enabled preserve order. Other subscriptions on the same topic receive the same messages without that guarantee.\n- **Cascading Redelivery**: Redelivering one message also redelivers every later message for that key, even ones already acknowledged, so ordered consumers must be idempotent.\n- **Head-of-Line Blocking**: Unacknowledged messages for one key can delay delivery for other keys. Keep handlers fast, and note that dead-letter forwarding is best effort when combined with ordering.\n\n## Acknowledgement, Retries, and Dead Letters\n\n- **At-Least-Once by Default**: Every subscription type delivers at least once, with no ordering guarantee unless ordering is enabled. A message that is not acknowledged within its ack deadline (10 seconds by default, up to 600 seconds) is delivered again, so consumers must tolerate duplicates. The [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) pattern makes that safe.[^pubsub-subscriptions][^pubsub-properties]\n- **Retry with Backoff**: A retry policy with exponential backoff spaces out redeliveries after negative acknowledgements or expired deadlines instead of retrying immediately.[^pubsub-properties]\n- **Dead-Letter Topics**: After a configurable number of delivery attempts, from 5 to 100, Pub/Sub forwards the message to a dead-letter topic, where it can be inspected and replayed without blocking the main flow.[^pubsub-dead-letter]\n\n## Backpressure\n\n- **Pull Consumers**: Flow control caps outstanding messages and bytes per client. When a limit is reached, the client library stops requesting messages until work drains, and the backlog waits in the subscription.[^pubsub-flow-control]\n- **Push Consumers**: Pub/Sub sizes concurrent push requests with a slow-start algorithm, widening the push window on success and narrowing it on failure. A run of negative acknowledgements triggers a push backoff that pauses delivery briefly.[^pubsub-push]\n- **Bound the Handler**: Cap the [Cloud Run](../entities/Cloud%20Run.md) handler with a maximum instance count so a surge cannot exhaust connections to [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).[^run-max-instances]\n- **Watch the Backlog**: Alert on the age of the oldest unacknowledged message, not only on message counts, because age shows directly when consumers fall behind.[^pubsub-monitoring]\n\n## Related Notes\n\n- [Cloud PubSub](../entities/Cloud%20PubSub.md)\n- [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 308.57,
-       "y": -166.18,
-       "z": 13.45
-     },
-     {
-       "id": "wiki/concepts/GKE Autopilot.md",
-       "label": "GKE Autopilot",
-       "baseName": "GKE Autopilot",
-       "group": "concept",
-       "color": "#34A853",
-       "badge": "Concept",
-       "type": "concept",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/kubernetes",
-         "architecture/containers",
-         "operations/managed-infrastructure"
-       ],
-       "aliases": [],
-       "inDegree": 9,
-       "outDegree": 8,
-       "degree": 17,
-       "pagerank": 0.3678,
-       "isOrphan": false,
-       "excerpt": "GKE Autopilot is a mode of operation for Google Kubernetes Engine in which Google Cloud runs the nodes. It sizes capacity from the resource requests in your Pod specifications and manages node configuration, autoscaling, upgrades, and security constraints. Tea...",
-       "markdown": "# GKE Autopilot\n\nGKE Autopilot is a mode of operation for [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) in which Google Cloud runs the nodes. It sizes capacity from the resource requests in your Pod specifications and manages node configuration, autoscaling, upgrades, and security constraints. Teams keep the full Kubernetes API but own workloads rather than virtual machines.[^autopilot-overview][^autopilot-comparison]\n\n## Operating Model\n\n- **Pod-Centric Capacity**: Autopilot configures nodes from the requests your containers declare. It assigns default requests to containers that omit them and enforces minimum and maximum values that depend on the compute class or hardware a Pod asks for, so explicit requests keep scheduling predictable.[^autopilot-requests]\n- **Hardened by Default**: Autopilot blocks privileged containers (apart from verified partner tooling) and SSH access to nodes, and enables Workload Identity Federation for GKE so Pods cannot read sensitive node metadata. Pods reach Google Cloud APIs with short-lived tokens instead of exported keys, as covered in [Workload Identity Federation](Workload%20Identity%20Federation.md).[^autopilot-security]\n- **Managed Upgrades**: Every Autopilot cluster is enrolled in a release channel, Regular by default, and Google Cloud upgrades the control plane and nodes within the maintenance windows and exclusions you set.[^autopilot-overview][^gke-release-channels]\n- **Regional and Shielded**: Autopilot clusters are regional, with Shielded GKE Nodes and Secure Boot preconfigured.[^autopilot-comparison]\n\n## Compute Selection Guide\n\n| Criterion | [Cloud Run](Cloud%20Run%20Serverless%20Containers.md) | GKE Autopilot |\n| :--- | :--- | :--- |\n| Unit of deployment | Service revision or job | Pod, Deployment, StatefulSet, or Job |\n| API surface | Cloud Run Admin API and service YAML | Full Kubernetes API, CRDs, and operators |\n| Scaling signal | Request concurrency and CPU, down to zero | Pod autoscalers, with nodes provisioned from Pod requests |\n| State | External stores only | StatefulSets with persistent volumes |\n| Networking controls | Ingress settings, IAM invoker checks, VPC egress | Services, Gateway API, and network policies |\n| Workload identity | Service account attached to the service | Kubernetes ServiceAccount through Workload Identity Federation for GKE |\n| Best fit | Stateless APIs, push handlers, batch jobs | Long-running services, sidecar-heavy Pods, Kubernetes-native tooling |\n\nThe [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) turns these criteria into a decision path. Many platforms run both. In the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md), the ingest API and loader run on [Cloud Run](../entities/Cloud%20Run.md), while the sessionizer runs on Autopilot because it holds open sessions in memory, keeps a long-lived streaming pull connection, and scales on subscription backlog rather than request rate.\n\n## Related Notes\n\n- [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md)\n- [Workload Identity Federation](Workload%20Identity%20Federation.md)\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 130.19,
-       "y": -222.06,
-       "z": -117.6
-     },
-     {
-       "id": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "label": "Legacy Unpartitioned Daily Batch Table",
-       "baseName": "Legacy Unpartitioned Daily Batch Table",
-       "group": "concept",
-       "color": "#34A853",
-       "badge": "Concept",
-       "type": "concept",
-       "status": "deprecated",
-       "updated": "",
-       "tags": [
-         "gcp/data",
-         "lifecycle/deprecated",
-         "anti-pattern/full-table-scan"
-       ],
-       "aliases": [],
-       "inDegree": 8,
-       "outDegree": 5,
-       "degree": 13,
-       "pagerank": 0.4053,
-       "isOrphan": false,
-       "excerpt": "[!WARNING] Deprecated This layout is superseded by BigQuery Partitioning and Clustering. The note stays in the vault so that older runbooks and queries that mention it still resolve, and so that the migration path below is easy to find. In this layout, a night...",
-       "markdown": "# Legacy Unpartitioned Daily Batch Table\n\n> [!WARNING] Deprecated\n> This layout is superseded by [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md). The note stays in the vault so that older runbooks and queries that mention it still resolve, and so that the migration path below is easy to find.\n\nIn this layout, a nightly batch job loads the previous day's export into a single unpartitioned [BigQuery](../entities/BigQuery.md) table, appending each day's rows and occasionally reloading the whole table. A common variant writes one table per day, such as `events_20261117`, and queries them with wildcard tables. Both work while data is small. Neither scales.\n\nThe [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records a concrete case: `analytics.events_daily_batch`, three years of nightly appends that every query read in full, retired in favor of the day-partitioned `analytics.events` table fed by streaming.\n\n## Why It Was Retired\n\n- **Every Query Scans Everything**: Without a partitioning column there is nothing to prune, so a query for yesterday's events reads the full history and bytes processed grow with every nightly load.[^bq-partitioned-tables]\n- **No Partition Filter Enforcement**: `require_partition_filter` applies only to partitioned tables, so nothing stops a dashboard from running full scans. The [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) treats this layout as a violation.[^bq-create-partitions]\n- **Retention Means Rewrites**: Removing old data takes `DELETE` statements over the whole table instead of letting partitions expire on their own.\n- **Reloads Are Not Idempotent**: Rerunning a failed night appends the same rows a second time unless the job deletes them first, because there is no single partition to overwrite.\n- **Date-Sharded Variant**: Per-day tables make BigQuery keep a separate schema and metadata for each shard, and may require a permission check on every table a query touches, which adds query overhead. Partitioned tables perform better.[^bq-partitioned-tables]\n\n## Migration Path\n\n1. **Backfill the Replacement**: Copy history into a partitioned and clustered table with `INSERT ... SELECT` from the legacy table, or create one with `CREATE TABLE ... PARTITION BY ... CLUSTER BY ... AS SELECT`, following [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md). Set `require_partition_filter` and a partition expiration from day one.[^bq-create-partitions]\n2. **Convert Shards**: For the date-sharded variant, the `bq partition` command converts a set of shards into a single ingestion-time partitioned table.[^bq-create-partitions]\n3. **Keep Readers Working**: Repoint dashboards to a compatibility view, such as `analytics.events_daily_batch_v`, that selects from the new table. Queries through the view must now carry a date filter.\n4. **Run Side by Side**: Keep both tables for a validation window, compare daily row counts, and confirm pruning with [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md).\n5. **Retire the Batch Load**: Stop the nightly load, then delete the legacy table. If a batch feed has to stay, point it at the day's partition with a partition decorator and load with `--replace=true`, so a rerun overwrites that one day instead of duplicating it.[^bq-load-partitions]\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md) (replacement)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md)\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 371.08,
-       "y": -100.87,
-       "z": -33.34
-     },
-     {
-       "id": "wiki/concepts/Workload Identity Federation.md",
-       "label": "Workload Identity Federation",
-       "baseName": "Workload Identity Federation",
-       "group": "concept",
-       "color": "#34A853",
-       "badge": "Concept",
-       "type": "concept",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/security",
-         "security/identity",
-         "security/keyless"
-       ],
-       "aliases": [],
-       "inDegree": 14,
-       "outDegree": 7,
-       "degree": 21,
-       "pagerank": 0.6361,
-       "isOrphan": false,
-       "excerpt": "A service account key is a long lived bearer credential: anyone who copies the JSON file can act as that service account until someone notices and revokes the key. Keyless authentication removes the file. Each workload proves who it is with a credential its pl...",
-       "markdown": "# Workload Identity Federation\n\nA service account key is a long-lived bearer credential: anyone who copies the JSON file can act as that service account until someone notices and revokes the key. Keyless authentication removes the file. Each workload proves who it is with a credential its platform already issues, and Google Cloud trades that credential for a short-lived access token.[^iam-key-practices]\n\n- **On Google Cloud Runtimes**: [Cloud Run](../entities/Cloud%20Run.md) and similar platforms do this for you. The workload runs as an attached service account, and the metadata server issues its tokens.[^run-identity]\n- **Everywhere Else**: For [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) Pods and workloads outside Google Cloud, Workload Identity Federation does the trade. The workload presents a Kubernetes ServiceAccount token, an OIDC token, or a SAML assertion to the Security Token Service, which verifies it and returns a federated token under the OAuth 2.0 token exchange specification.[^iam-wif]\n\n## How the Exchange Works\n\n`​``mermaid\nflowchart LR\n  subgraph Workloads[\"Workloads\"]\n    Run[\"Cloud Run service\"]\n    Pod[\"GKE Pod\"]\n    Ext[\"CI or on-premises job\"]\n  end\n  Run -->|\"metadata server\"| Token[\"Short-lived access token\"]\n  Pod -->|\"GKE metadata server and STS\"| Token\n  Ext -->|\"OIDC or SAML token to STS\"| Token\n  Token --> APIs[\"Google Cloud APIs\"]\n  Token --> SQL[\"Cloud SQL IAM database login\"]\n`​``\n\n1. **Trust**: A workload identity pool trusts an identity provider. Attribute mappings translate claims in the provider's tokens into Google Cloud attributes, and an attribute condition, written in CEL, rejects any credential whose attributes do not match.[^iam-wif]\n2. **Exchange**: The workload sends its token to the Security Token Service and receives a short-lived federated token in return.[^iam-wif]\n3. **Authorize**: IAM roles are granted to the federated principal directly, or the principal is allowed to impersonate a service account. Neither path involves an exported key.[^iam-wif]\n\n## Keyless Paths by Runtime\n\n| Runtime | Keyless mechanism | Identity that IAM sees |\n| :--- | :--- | :--- |\n| [Cloud Run](../entities/Cloud%20Run.md) service or job | Attached service account, tokens from the metadata server | The attached service account |\n| [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) Pod | Workload Identity Federation for GKE, enabled by default on [GKE Autopilot](GKE%20Autopilot.md) | A principal for the Kubernetes ServiceAccount, or a service account it impersonates |\n| CI/CD or on-premises job | Workload identity pool with an OIDC or SAML 2.0 provider | A federated principal built from mapped token attributes |\n| [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) login | Automatic IAM database authentication through the Cloud SQL Auth Proxy or a language connector | An IAM database user named after the service account |\n\n- **Cloud Run**: Give each service and job its own user-managed service account instead of the Compute Engine default account, and never point `GOOGLE_APPLICATION_CREDENTIALS` at a key file. Client libraries request tokens from the instance metadata server automatically.[^run-identity]\n- **GKE**: Enabling the feature creates a fixed workload identity pool named `PROJECT_ID.svc.id.goog`. Grant roles to principals such as `principal://iam.googleapis.com/projects/PROJECT_NUMBER/locations/global/workloadIdentityPools/PROJECT_ID.svc.id.goog/subject/ns/NAMESPACE/sa/KSA_NAME`. The GKE metadata server on every node intercepts credential requests from Pods and obtains tokens for the Pod's Kubernetes ServiceAccount rather than the node's service account.[^gke-wif]\n- **Deployment Pipelines**: Federate the CI/CD system's OIDC tokens and pin attribute conditions to the exact repository and branch, so the pipeline needs no long-lived deploy key.[^iam-wif-pipelines]\n- **Cloud SQL for PostgreSQL**: With automatic IAM database authentication, the connector requests and refreshes one-hour OAuth 2.0 access tokens and presents them in place of a password. A service account's database user is its email without the `.gserviceaccount.com` suffix, for example `events-loader@my-project.iam`.[^sql-iam-auth]\n\n## SPIFFE Identities for Workload-to-Workload mTLS\n\nFederation covers calls to Google Cloud APIs. For calls between workloads, managed workload identities, which are built on SPIFFE and in Preview for GKE at the time of writing, provision X.509 credentials and trust anchors from Certificate Authority Service so services can authenticate each other over mutual TLS. A GKE workload's SPIFFE ID uses the same pool as its trust domain, in the form `spiffe://PROJECT_ID.svc.id.goog/ns/NAMESPACE/sa/KSA_NAME`. The identity a Pod presents to Google Cloud APIs and the identity it presents to its peers therefore stay aligned, and neither depends on a shared secret.[^managed-wi]\n\n## Guardrails\n\n- **Block Key Creation**: Enforce the `iam.managed.disableServiceAccountKeyCreation` organization policy constraint so new keys cannot be created, then find and delete the keys that already exist.[^org-policy-keys][^iam-key-practices]\n- **Constrain Federation**: Write attribute conditions that pin the exact repository, branch, or workload, so a token from an unrelated user of the same identity provider cannot be exchanged.[^iam-wif]\n- **One Identity per Workload**: Give each application its own single-purpose service account so audit logs stay attributable and a compromised workload cannot borrow another workload's permissions.[^iam-sa-practices]\n\n## Related Notes\n\n- [Cloud Run](../entities/Cloud%20Run.md)\n- [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md)\n- [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 200.69,
-       "y": 89.32,
-       "z": -110.41
-     },
-     {
-       "id": "wiki/concepts/index.md",
-       "label": "Core Concepts",
-       "baseName": "index",
-       "group": "anchor",
-       "color": "#EA4335",
-       "badge": "Anchor",
-       "type": "anchor",
-       "status": "stable",
-       "updated": "",
-       "tags": [],
-       "aliases": [],
-       "inDegree": 1,
-       "outDegree": 9,
-       "degree": 10,
-       "pagerank": 0.0188,
-       "isOrphan": false,
-       "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery Partition Pruning Check: Attested BigQuery SQL computation that ranks recent single table queries on partitioned tables by the share of the table they scanned, exposing partition filte...",
-       "markdown": "# Core Concepts\n\nOKF v0.3 subdirectory index for `wiki/concepts/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md): Attested BigQuery SQL computation that ranks recent single-table queries on partitioned tables by the share of the table they scanned, exposing partition filters that fail to prune.\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md): Table layout techniques in BigQuery that divide data by a partitioning column and sort storage blocks by clustering columns, so filtered queries read less data and finish faster.\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md): Request-driven container platform that runs stateless services and run-to-completion jobs on Google Cloud, scaling from zero without cluster operations.\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md): Design principles for decoupling producers and consumers with Pub/Sub topics and subscriptions, covering pull and push delivery, ordering keys, acknowledgement, dead-lettering, and backpressure.\n- [GKE Autopilot](GKE%20Autopilot.md): Mode of Google Kubernetes Engine in which Google Cloud provisions, scales, upgrades, and hardens the nodes, so teams operate Kubernetes workloads rather than virtual machines.\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md): Deprecated BigQuery layout in which a nightly batch job appends each day's export to one unpartitioned table, forcing full-table scans; superseded by partitioned and clustered tables.\n- [Workload Identity Federation](Workload%20Identity%20Federation.md): Keyless authentication in which workloads trade platform-issued OIDC, SAML, or Kubernetes credentials for short-lived Google Cloud tokens instead of storing service account JSON keys.\n",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 66.49,
-       "y": 152.81,
-       "z": 72.93
-     },
-     {
-       "id": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "label": "Cloud Run vs GKE Autopilot Decision Matrix",
-       "baseName": "Cloud Run vs GKE Autopilot Decision Matrix",
-       "group": "synthesis",
-       "color": "#00ACC1",
-       "badge": "Synthesis",
-       "type": "synthesis",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/compute",
-         "synthesis/decision-matrix",
-         "architecture/containers"
-       ],
-       "aliases": [],
-       "inDegree": 11,
-       "outDegree": 15,
-       "degree": 26,
-       "pagerank": 0.419,
-       "isOrphan": false,
-       "excerpt": "Cloud Run and Google Kubernetes Engine in Autopilot mode both run the same container image without node management by the team. The decision is how much of the Kubernetes API the workload needs. Cloud Run is best suited to stateless, request driven and event d...",
-       "markdown": "# Cloud Run vs GKE Autopilot Decision Matrix\n\n[Cloud Run](../entities/Cloud%20Run.md) and [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) in Autopilot mode both run the same container image without node management by the team. The decision is how much of the Kubernetes API the workload needs. Cloud Run is best suited to stateless, request-driven and event-driven services, while GKE is best suited to stateful applications, complex microservices, and cases where deep control over Kubernetes is essential.[^gke-and-cloud-run]\n\n## Decision Table\n\n| Criterion | Lean toward [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) | Lean toward [Autopilot](../concepts/GKE%20Autopilot.md) | Related note |\n| :--- | :--- | :--- | :--- |\n| Infrastructure to operate | No cluster to create or manage[^run-overview] | Google manages nodes, while the team stays responsible for the core Kubernetes aspects[^gke-autopilot-overview][^gke-and-cloud-run] | [Autopilot concept](../concepts/GKE%20Autopilot.md) |\n| Workload shape | Stateless services, functions, and jobs that run to completion[^gke-and-cloud-run] | Stateful applications and complex microservices with specific resource needs[^gke-and-cloud-run] | [Reference architecture](Google%20Cloud%20Serverless%20Analytics%20Reference.md) |\n| Kubernetes API | Not needed by the workload | Operators, custom resources, or existing manifests are part of the design | [GKE](../entities/Google%20Kubernetes%20Engine.md) |\n| Scaling | Request-driven, down to zero instances when idle[^run-autoscaling] | Replica counts follow CPU, memory, or custom metrics | [Serverless containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) |\n| Request shape | HTTP, gRPC, or WebSocket requests that finish within the timeout, 5 minutes by default and 60 at most[^run-overview][^run-request-timeout] | Custom TCP or UDP protocols, or work that outlives a request timeout | [Cloud Run](../entities/Cloud%20Run.md) |\n| Event consumption | Push delivery to a service, or a worker pool for always-on pull consumers[^run-overview] | Consumers that also need Kubernetes scheduling, storage, or operators | [Pub/Sub pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) |\n| State | State is kept in [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](../entities/BigQuery.md) | Pods need stable identities or a persistent volume for each replica | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| Rollouts | Built-in revision traffic splitting[^run-rollouts] | Rolling updates, with canaries added through a gateway or delivery pipeline | [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Identity | A service account attached to each service[^run-service-identity] | Kubernetes ServiceAccounts referenced directly in IAM policies[^gke-workload-identity] | [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| Tracing | Not a differentiator: OpenTelemetry spans are exported the same way | Not a differentiator: OpenTelemetry spans are exported the same way | [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n\n## Illustrative Workload Mix\n\nThe chart below is a planning example for a platform team that sorts its container workloads by class. The percentages are illustrative, not measured data. Replace them with your own inventory before using the chart in a review.\n\n`​``mermaid\npie title Illustrative workload mix by class\n  \"Stateless HTTP APIs\" : 40\n  \"Event-driven consumers\" : 20\n  \"Scheduled and batch jobs\" : 15\n  \"Stateful services\" : 15\n  \"Operators and custom agents\" : 10\n`​``\n\n| Workload class | Usual home | Reason |\n| :--- | :--- | :--- |\n| Stateless HTTP APIs | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) service | Request-driven scaling and revision traffic splitting cover the need |\n| Event-driven consumers | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) service or worker pool | Push and pull consumers of [Pub/Sub](../entities/Cloud%20PubSub.md) run without a cluster |\n| Scheduled and batch jobs | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) job | The task runs to completion and then releases its instances |\n| Stateful services | [Autopilot](../concepts/GKE%20Autopilot.md) | Stable pod identity and persistent volumes are Kubernetes features |\n| Operators and custom agents | [Autopilot](../concepts/GKE%20Autopilot.md) | Custom resources and controllers require the Kubernetes API |\n\nIn this example, the first three classes, 75 percent of workloads, lean toward Cloud Run and the remaining 25 percent lean toward Autopilot.\n\n## Applied to the Design Brief\n\n[Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) places three components with the same criteria:\n\n| Component | Runtime | Deciding factors |\n| :--- | :--- | :--- |\n| Ingest API | [Cloud Run](../entities/Cloud%20Run.md) | Stateless, request-driven, and bursty, with scaling to zero overnight |\n| Loader | [Cloud Run](../entities/Cloud%20Run.md) | Stateless, one push request for each message from [Pub/Sub](../entities/Cloud%20PubSub.md) |\n| Sessionizer | [GKE](../entities/Google%20Kubernetes%20Engine.md) in [Autopilot](../concepts/GKE%20Autopilot.md) mode | In-memory session state, a long-lived streaming pull connection, and scaling on backlog |\n\nThe brief leaves one question open: Cloud Run worker pools, which handle always-on pull workloads, were not evaluated for the sessionizer.[^run-overview] If they meet its state and scaling needs, that placement should be revisited.\n\n## Decision Rules\n\n- **Start with the simpler runtime**: Place a new stateless workload on Cloud Run and move it only when it needs something Cloud Run does not offer for that workload shape. The same image runs on both platforms, and the Cloud Run Admin API v1 is designed to be compatible with the Kubernetes API, which keeps a later move small.[^gke-and-cloud-run]\n- **Treat Kubernetes features as hard requirements**: Custom resources, operators, per-replica persistent volumes, and non-HTTP protocols point to Autopilot regardless of team preference.\n- **Use both when the system has both shapes**: Running some workloads on each platform is a supported strategy.[^gke-and-cloud-run] [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md) does exactly that, with ingestion on Cloud Run and stateful processing on Autopilot.\n- **Keep the cross-cutting controls identical**: Identity, tracing, and idempotent event handling should not depend on the runtime. [Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md) applies to both.\n- **Revisit when the shape changes**: A Cloud Run service that has grown always-on instances and several sidecars, or a Deployment that is one stateless container scaled by request load, is a sign the workload sits on the wrong side of the table.\n\n## Related Notes\n\n- [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) and [GKE Autopilot](../concepts/GKE%20Autopilot.md) describe each runtime on its own terms.\n- [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) details the Cloud Run rollout model referenced in the table.\n- [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) covers keyless identity for both runtimes.",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -292.35,
-       "y": 322.85,
-       "z": -170.33
-     },
-     {
-       "id": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "label": "Google Cloud Serverless Analytics Reference",
-       "baseName": "Google Cloud Serverless Analytics Reference",
-       "group": "synthesis",
-       "color": "#00ACC1",
-       "badge": "Synthesis",
-       "type": "synthesis",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/architecture",
-         "synthesis/serverless",
-         "architecture/event-driven"
-       ],
-       "aliases": [],
-       "inDegree": 18,
-       "outDegree": 20,
-       "degree": 38,
-       "pagerank": 0.8878,
-       "isOrphan": false,
-       "excerpt": "This synthesis connects stateless ingestion on Cloud Run, asynchronous delivery through Pub/Sub, stateful processing on Google Kubernetes Engine, a deduplication ledger in Cloud SQL for PostgreSQL, and partitioned analytics in BigQuery into one composable refe...",
-       "markdown": "# Google Cloud Serverless Analytics Reference\n\nThis synthesis connects stateless ingestion on [Cloud Run](../entities/Cloud%20Run.md), asynchronous delivery through [Pub/Sub](../entities/Cloud%20PubSub.md), stateful processing on [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md), a deduplication ledger in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), and partitioned analytics in [BigQuery](../entities/BigQuery.md) into one composable reference pattern.[^gcp-arch-center] It generalizes the platform described in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) and the table rules in [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md).\n\n## End-to-End Sequence\n\n`​``mermaid\nsequenceDiagram\n  autonumber\n  participant Client as Client\n  participant Ingest as Cloud Run ingest API\n  participant Topic as Pub/Sub topic\n  participant Loader as Cloud Run loader\n  participant SQL as Cloud SQL ledger\n  participant BQ as BigQuery\n  participant GKE as GKE sessionizer\n  Client->>Ingest: POST /events with traceparent\n  Ingest->>Topic: Publish with event_id\n  Ingest-->>Client: Success after publish is acknowledged\n  Topic->>Loader: Push delivery\n  Loader->>SQL: Look up event_id\n  Loader->>BQ: Append row to analytics.events\n  Loader->>SQL: Insert event_id\n  Loader-->>Topic: Success response acknowledges\n  Topic->>GKE: Streaming pull with ordering keys\n  GKE->>BQ: Write closed sessions\n  Note over Topic,Loader: Five failed deliveries go to a dead-letter topic\n`​``\n\n## Component Roles\n\n| Layer | Service | Role in the flow | Governing notes |\n| :--- | :--- | :--- | :--- |\n| Ingestion edge | [Cloud Run](../entities/Cloud%20Run.md) | Validates each event, publishes it, and reports success only after the publish is acknowledged | [Serverless containers](../concepts/Cloud%20Run%20Serverless%20Containers.md), [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Event backbone | [Pub/Sub](../entities/Cloud%20PubSub.md) | Buffers events and delivers them at least once to a push and a pull subscription[^pubsub-subscriptions] | [Pub/Sub pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md), [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| Stateless loading | [Cloud Run](../entities/Cloud%20Run.md) | Turns each pushed message into one appended row | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n| Stateful processing | [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) | Holds open sessions in memory and scales on backlog, on Autopilot | [GKE Autopilot](../concepts/GKE%20Autopilot.md), [Decision matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) |\n| Deduplication ledger | [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Records each processed `event_id` under a primary key | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| Analytics | [BigQuery](../entities/BigQuery.md) | Stores events in a table partitioned by day and clustered by tenant and event type[^bq-partitioned-tables] | [Partitioning and clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [Filter guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) |\n\n## Design Decisions\n\n- **Success means published**: The ingestion service validates, publishes, and only then answers the client. Slow or failing downstream work never holds a client connection open, and an accepted event no longer depends on the ingest instance.\n- **One topic, two delivery modes**: A push subscription drives the stateless loader, and a pull subscription with ordering keys feeds the stateful consumer. [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) explains the choice.\n- **Each workload on the runtime that fits it**: Stateless, request-driven services suit Cloud Run. Stateful applications and workloads that need deep control over Kubernetes suit GKE.[^gke-and-cloud-run] [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) gives the criteria.\n- **Idempotency instead of exactly-once**: Delivery is at least once, so the loader follows [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) and the events table keeps `event_id` for read-time deduplication.\n- **No stored credentials**: Cloud Run services use their attached identity, GKE pods use Workload Identity Federation for GKE, and the loader signs in to PostgreSQL with IAM database authentication. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Partitioned by default**: Event tables follow [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), and [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) rejects queries that cannot prune. This replaces the layout recorded in [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md).\n- **One trace per event**: The `traceparent` context travels in message attributes from the HTTP request to the warehouse write, following [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Alternative Considered\n\nA BigQuery subscription can write messages straight to a table with no consumer code.[^pubsub-bigquery-subscriptions] The design brief set it aside because its loader also validates and reshapes payloads. It remains the simpler choice when messages can land unchanged.\n\n## Architectural Composition\n\n- **Stateless edge and ingestion**: Deploy bursty HTTP APIs and webhook receivers on [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) so capacity follows demand, and release them with [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Asynchronous backbone**: Use the delivery modes in [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) to separate ingestion from processing and to absorb bursts.\n- **Stateful and operator-driven services**: Run long-lived Kubernetes workloads, custom controllers, and multi-container pods on [GKE Autopilot](../concepts/GKE%20Autopilot.md).\n- **Analytical storage layout**: Land telemetry in tables configured with [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) and validate scan efficiency with [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md).\n\n## Operating the Reference\n\n[Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md) turns the decisions above into launch gates: keyless identity, an end-to-end trace, a tested rollback, duplicate-safe consumers, and bounded analytical scans.\n\n## Source Context\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) supplies the components, targets, and runtime decisions.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) supplies the table layout, scan, and access rules.",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -82.99,
-       "y": 56.5,
-       "z": -180.5
-     },
-     {
-       "id": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "label": "Production Readiness and Observability Checklist",
-       "baseName": "Production Readiness and Observability Checklist",
-       "group": "synthesis",
-       "color": "#00ACC1",
-       "badge": "Synthesis",
-       "type": "synthesis",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/operations",
-         "synthesis/production-readiness",
-         "architecture/observability"
-       ],
-       "aliases": [],
-       "inDegree": 18,
-       "outDegree": 15,
-       "degree": 33,
-       "pagerank": 0.9449,
-       "isOrphan": false,
-       "excerpt": "This checklist is the launch gate for Google Cloud Serverless Analytics Reference. It unites five controls that are each defined in their own note, and asks for one piece of verifiable evidence per control. The selection follows the operational excellence and ...",
-       "markdown": "# Production Readiness and Observability Checklist\n\nThis checklist is the launch gate for [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md). It unites five controls that are each defined in their own note, and asks for one piece of verifiable evidence per control. The selection follows the operational excellence and reliability pillars of the Well-Architected Framework: define objectives, monitor comprehensively, manage change, and recover automatically.[^waf-operational-excellence][^waf-reliability]\n\n## Gate Order\n\n`​``mermaid\nflowchart LR\n  Identity[Keyless identity] --> Trace[End-to-end trace]\n  Trace --> Rollout[Safe rollout]\n  Rollout --> Consumer[Duplicate-safe consumers]\n  Consumer --> Scans[Bounded analytical scans]\n  Scans --> Launch([Production launch])\n`​``\n\nThe order is deliberate. Telemetry export and database access depend on identity, the rollout gate needs traces as evidence, and the consumer and scan gates are verified by replaying traffic through a release that can be rolled back.\n\n## Launch Gates\n\n| Gate | Control | Pass criteria | Evidence | Owning note |\n| :--- | :--- | :--- | :--- | :--- |\n| 1 | Keyless identity | No user-managed service account keys exist. Workloads use attached or federated identities, and database logins use IAM authentication.[^iam-wif][^sql-iam-auth] | Empty key inventory and reviewed IAM bindings | [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| 2 | End-to-end trace | One synthetic event produces a single trace in Cloud Trace that covers the HTTP request, the publish, the consumer, and the SQL statement.[^cloud-trace-docs] | Link to the trace | [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n| 3 | Safe rollout | New revisions start with no traffic and pass a canary gate with a fixed hold at each step, and the rollback command has been exercised. | Record of the last rollback drill | [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| 4 | Duplicate-safe consumers | Delivering the same event twice produces one durable effect. The dead-letter topic has a subscription and an alert.[^pubsub-monitoring] | Replay test result and alert policy | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| 5 | Bounded analytical scans | Event tables require a partition filter, scheduled queries set a scan limit, and recent job history shows no unexpected full scans.[^bq-jobs-view] | Output of the attested computation | [Pruning check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) |\n\n## Signals to Alert On\n\n| Signal | Source | What it protects |\n| :--- | :--- | :--- |\n| Error budget consumption | Service-level objective on the [Cloud Run](../entities/Cloud%20Run.md) service[^slo-monitoring] | Stops a rollout before users notice |\n| Oldest unacknowledged message age | Regional backlog metric on the [Pub/Sub](../entities/Cloud%20PubSub.md) subscription[^pubsub-monitoring] | Shows a consumer that is falling behind |\n| Dead-letter message count | Forwarding metric on the same subscription[^pubsub-monitoring] | Surfaces poison messages |\n| Connection saturation | Database metrics for [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Catches a consumer or canary that exhausts connections |\n| Bytes processed per query | Job history in [BigQuery](../entities/BigQuery.md)[^bq-jobs-view] | Detects pruning regressions on event tables |\n\n## What the Controls Share\n\n- **Identity comes first**: Trace exporters, publishers, and database clients all authenticate as the workload. When identity is misconfigured the first symptom is often missing telemetry, which looks like an observability fault. Closing [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) first removes that ambiguity.\n- **Idempotency makes rollback safe**: A rollback replays work that was in flight. Without the deduplication keys from [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) would trade one incident for another.\n- **Tracing is the evidence for the other gates**: The revision attribute shows which revision handled a request, repeated process spans show retries, and the SQL comment ties a slow statement to its request. [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) is therefore a dependency of the rollout and consumer gates, not an optional extra.\n- **Prevention and measurement are different controls**: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) blocks unfiltered queries at query time, while [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures what queries actually scanned. The gate asks for both because a required filter can still be too wide.\n\n## Review Cadence\n\n- **Before the first launch**: Pass all five gates and record the evidence.\n- **Every release**: Run gates 2 and 3 in the delivery pipeline.\n- **Weekly**: Run [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) over the last 7 days of jobs, as the governance notes require, and review the dead-letter subscription.\n- **After an incident**: Add the signal that would have caught it, then update this note.\n\n## Source Context\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) states the targets behind gates 1 to 4: no exported keys, one trace for each event, a staged rollout, and duplicates removable by `event_id`.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) states the rules behind gate 5 and leaves open whether the pruning check should block a deployment or only report.\n\n## Related Notes\n\n- [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md) is the architecture these gates protect.\n- [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) explains why the gates do not depend on the runtime.\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery behavior behind gate 4.\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) is the preventive half of gate 5.",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -353.39,
-       "y": 252.92,
-       "z": -53.86
-     },
-     {
-       "id": "wiki/synthesis/index.md",
-       "label": "Synthesis",
-       "baseName": "index",
-       "group": "anchor",
-       "color": "#EA4335",
-       "badge": "Anchor",
-       "type": "anchor",
-       "status": "stable",
-       "updated": "",
-       "tags": [],
-       "aliases": [],
-       "inDegree": 1,
-       "outDegree": 5,
-       "degree": 6,
-       "pagerank": 0.0188,
-       "isOrphan": false,
-       "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). Cloud Run vs GKE Autopilot Decision Matrix: Criteria for placing a containerized workload on Cloud Run or GKE Autopilot, with a decision table and an illustrative workload mix. Google Cloud Ser...",
-       "markdown": "# Synthesis\n\nOKF v0.3 subdirectory index for `wiki/synthesis/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md): Criteria for placing a containerized workload on Cloud Run or GKE Autopilot, with a decision table and an illustrative workload mix.\n- [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md): Reference architecture combining Cloud Run ingestion and loading, Pub/Sub delivery, a stateful GKE Autopilot consumer, a Cloud SQL for PostgreSQL deduplication ledger, and partitioned BigQuery analytics.\n- [Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md): Five launch gates for the serverless analytics reference: keyless identity, end-to-end tracing, safe rollout, duplicate-safe consumers, and bounded analytical scans.\n",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 71.96,
-       "y": 202.81,
-       "z": -70.39
-     },
-     {
-       "id": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "label": "Idempotent Event Consumer and Dead-Letter Queue",
-       "baseName": "Idempotent Event Consumer and Dead-Letter Queue",
-       "group": "pattern",
-       "color": "#FBBC04",
-       "badge": "Pattern",
-       "type": "pattern",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/messaging",
-         "pattern/reliability",
-         "architecture/event-driven"
-       ],
-       "aliases": [],
-       "inDegree": 14,
-       "outDegree": 10,
-       "degree": 24,
-       "pagerank": 0.6821,
-       "isOrphan": false,
-       "excerpt": "An idempotent consumer records a deduplication key together with the effect of a message, so a redelivered message changes nothing. A dead letter topic takes messages that keep failing out of the main subscription, so one bad payload cannot stall the backlog. ...",
-       "markdown": "# Idempotent Event Consumer and Dead-Letter Queue\n\nAn **idempotent consumer** records a deduplication key together with the effect of a message, so a redelivered message changes nothing. A **dead-letter topic** takes messages that keep failing out of the main subscription, so one bad payload cannot stall the backlog. Together they make at-least-once delivery from [Pub/Sub](../entities/Cloud%20PubSub.md) safe to land in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](../entities/BigQuery.md).\n\n## Problem\n\n- **Redelivery is normal**: Pub/Sub offers at-least-once delivery by default. A message is redelivered when it is not acknowledged before its deadline, and in rare cases even after an acknowledgment succeeded.[^pubsub-subscriptions]\n- **Exactly-once delivery has a narrow scope**: It is available only on pull subscriptions and only within a single region. Push and export subscriptions do not support it, and a publisher that retries can still create several messages with different message IDs for one logical event.[^pubsub-exactly-once]\n- **Poison messages block healthy ones**: A message that can never be processed is retried until it expires, which consumes consumer capacity and hides the real backlog.[^pubsub-dead-letter]\n\n## Solution\n\n`​``mermaid\nflowchart TD\n  Topic[Events topic] --> Sub[Subscription with retry policy]\n  Sub --> Consumer[Idempotent consumer]\n  Sub -.->|Delivery attempts exhausted| DLT[Dead-letter topic]\n  Consumer --> Check{Event ID already recorded?}\n  Check -->|No| Write[Apply effect and record event ID]\n  Check -->|Yes| Skip[Skip the effect]\n  Write --> Ack[Acknowledge]\n  Skip --> Ack\n  DLT --> Triage[Triage subscription and replay tool]\n`​``\n\nThree rules hold the pattern together:\n\n- **Key on the event, not the delivery**: The producer assigns an `event_id` once, before the first publish attempt, and sends it with the message. The Pub/Sub message ID is not a safe key, because publisher retries can produce more than one ID for the same event.[^pubsub-exactly-once]\n- **Make it durable, then acknowledge**: The consumer acknowledges only after both the effect and the key are stored. A crash before the acknowledgment causes a redelivery, which the key check absorbs.\n- **Bound the retries**: The subscription uses exponential backoff and forwards a message to a dead-letter topic after a fixed number of delivery attempts.[^pubsub-retry-policy][^pubsub-dead-letter]\n\n## Sink Recipes\n\n| Sink | Deduplication mechanism | Remaining gap |\n| :--- | :--- | :--- |\n| [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), effect and key in one database | A unique constraint on `event_id`, written in the same transaction as the business change with `INSERT ... ON CONFLICT DO NOTHING` | None. The transaction commits both or neither. |\n| [BigQuery](../entities/BigQuery.md) append guarded by a [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) ledger | Look up `event_id` in the ledger, append the row, insert the key, then acknowledge | A crash between the append and the insert can leave a duplicate row, which readers remove by `event_id`. |\n| [BigQuery](../entities/BigQuery.md) through a committed Storage Write API stream | Row offsets give exactly-once appends within the stream. The default stream is at-least-once.[^bq-storage-write-api] | A replay through a different stream is not detected, so `event_id` stays in the table. |\n| [BigQuery](../entities/BigQuery.md) through a BigQuery subscription | Pub/Sub writes rows without consumer code and without exactly-once delivery, so readers deduplicate on `event_id`.[^pubsub-exactly-once] | A row that cannot be written is negatively acknowledged and can be forwarded to a dead-letter topic with an error attribute.[^pubsub-bigquery-subscriptions] |\n\nThe second row is the loader design in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md): a `processed_events` ledger with a primary key on `event_id`, and a deduplicating view for readers that need exact counts.\n\nWhen the effect and the key live in the same [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) database, one transaction covers both:\n\n`​``sql\nBEGIN;\n\nINSERT INTO processed_events (event_id, received_at)\nVALUES (:event_id, now())\nON CONFLICT (event_id) DO NOTHING;\n\n-- Run the business change only when the insert above affected one row.\nUPDATE tenant_usage\nSET event_count = event_count + 1\nWHERE tenant_id = :tenant_id;\n\nCOMMIT;\n`​``\n\nRead-time deduplication in [BigQuery](../entities/BigQuery.md) keeps one row per key. The partition filter comes before the window function, so the query still satisfies [Partition Filter Enforcement Guardrail](Partition%20Filter%20Enforcement%20Guardrail.md):\n\n`​``sql\nSELECT *\nFROM analytics.events\nWHERE event_ts >= TIMESTAMP_SUB(CURRENT_TIMESTAMP(), INTERVAL 1 DAY)\nQUALIFY ROW_NUMBER() OVER (PARTITION BY event_id ORDER BY event_ts) = 1;\n`​``\n\n## Dead-Letter Configuration\n\n- **Attach it to the subscription**: A dead-letter topic is a subscription property, with a maximum number of delivery attempts between 5 and 100.[^pubsub-dead-letter]\n- **Grant the forwarding roles**: The Pub/Sub service account needs permission to publish to the dead-letter topic and to acknowledge on the source subscription. Delivery attempts are counted only when these permissions are in place.[^pubsub-dead-letter]\n- **Give the dead-letter topic its own subscription**: A separate subscription receives the forwarded messages for analysis and replay.[^pubsub-dead-letter]\n- **Expect an approximate count**: Forwarding is best effort, so a message can arrive a few more times than the configured maximum. The idempotency key covers that gap.[^pubsub-dead-letter]\n- **Back off between attempts**: Subscriptions redeliver immediately by default. An exponential backoff policy, with delays between 0 and 600 seconds, gives a failing dependency time to recover.[^pubsub-retry-policy]\n- **Use the forwarding attributes**: Forwarded messages carry `CloudPubSubDeadLetterSourceSubscription` and `CloudPubSubDeadLetterSourceDeliveryCount`, which a replay tool can use to route messages back.[^pubsub-dead-letter]\n\nThe push subscription from the design brief, with five delivery attempts before forwarding:\n\n`​``bash\ngcloud pubsub subscriptions create loader-push \\\n  --topic=events-raw \\\n  --push-endpoint=LOADER_URL \\\n  --push-auth-service-account=PUSH_INVOKER_SERVICE_ACCOUNT \\\n  --ack-deadline=60 \\\n  --min-retry-delay=10s \\\n  --max-retry-delay=600s \\\n  --dead-letter-topic=events-dead-letter \\\n  --max-delivery-attempts=5\n`​``\n\n## Operational Signals\n\n- **Backlog age**: Alert on `subscription/oldest_unacked_message_age_by_region` to catch a consumer that is falling behind.[^pubsub-monitoring]\n- **Dead-letter volume**: Alert when `subscription/dead_letter_message_count` rises above zero.[^pubsub-monitoring]\n- **Duplicates absorbed**: Count skipped effects in the consumer. A sudden rise usually means the acknowledgment deadline is shorter than the processing time.\n- **Trace continuity**: Carry trace context in message attributes so a dead-lettered message can be tied back to the request that produced it, as described in [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Trade-offs\n\n- **Key storage grows**: Prune ledger rows once they are older than the longest window in which a message could still be redelivered or replayed.\n- **Ordering multiplies duplicates**: On a subscription with ordering keys, redelivering one message also redelivers every later message for that key, even acknowledged ones.[^pubsub-ordering] An ordered consumer needs the key check more, not less.\n- **External side effects are not covered**: An email or a call to another API is outside the stored effect. Pass `event_id` to the downstream service as its idempotency token.\n- **A ledger adds a dependency**: Every delivery now needs the database. Cap consumer instances and pool connections so a burst of deliveries does not exhaust [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).\n\n## Related Notes\n\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery modes this pattern builds on.\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) is the source of the loader, ledger, and dead-letter settings used as examples here.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) relies on idempotent handlers so work retried during a rollback is safe.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) turns this pattern into a launch gate.\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md) shows where the consumer sits in the end-to-end flow.",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 324.64,
-       "y": 98.76,
-       "z": -32.1
-     },
-     {
-       "id": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "label": "OpenTelemetry Trace Propagation Across Services",
-       "baseName": "OpenTelemetry Trace Propagation Across Services",
-       "group": "pattern",
-       "color": "#FBBC04",
-       "badge": "Pattern",
-       "type": "pattern",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/observability",
-         "pattern/distributed-tracing",
-         "opentelemetry/context-propagation"
-       ],
-       "aliases": [],
-       "inDegree": 13,
-       "outDegree": 9,
-       "degree": 22,
-       "pagerank": 0.5792,
-       "isOrphan": false,
-       "excerpt": "OpenTelemetry is a vendor neutral framework for generating and exporting traces, metrics, and logs.[^otel docs] This pattern uses it to carry one W3C context from the first HTTP request through Cloud Run, across Pub/Sub, and into Cloud SQL for PostgreSQL, so C...",
-       "markdown": "# OpenTelemetry Trace Propagation Across Services\n\nOpenTelemetry is a vendor-neutral framework for generating and exporting traces, metrics, and logs.[^otel-docs] This pattern uses it to carry one W3C `traceparent` context from the first HTTP request through [Cloud Run](../entities/Cloud%20Run.md), across [Pub/Sub](../entities/Cloud%20PubSub.md), and into [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), so Cloud Trace can show the whole path of an event as one trace.[^cloud-trace-docs]\n\n## Problem\n\n- **Each hop keeps its own telemetry**: Without a shared trace ID, latency and errors cannot be attributed across service boundaries.\n- **Asynchronous hops lose context**: HTTP instrumentation forwards headers automatically. A message broker and a database do not, unless the design carries the context for them.\n- **Partial traces mislead**: A trace that ends at the publish call suggests the request finished, while the consumer may still be retrying.\n\n## The Context\n\nThe `traceparent` header has four fields: a version, a 32-character trace ID, a 16-character parent span ID, and trace flags in which `01` means the parent sampled the span.[^cloud-trace-context]\n\n`​``text\ntraceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01\n`​``\n\nOpenTelemetry's default propagator reads and writes this header.[^otel-context-propagation] Google Cloud services that propagate trace context typically accept both `traceparent` and the older `X-Cloud-Trace-Context` header. New code should send `traceparent` and treat the older header as a fallback.[^cloud-trace-context]\n\n## Hop-by-Hop Design\n\n`​``mermaid\nsequenceDiagram\n  participant Client as Client\n  participant Run as Cloud Run API\n  participant Topic as Pub/Sub topic\n  participant Worker as Consumer\n  participant SQL as Cloud SQL\n  participant Trace as Cloud Trace\n  Client->>Run: HTTP request with traceparent\n  Run->>Topic: Publish with context attribute\n  Topic->>Worker: Deliver message\n  Note over Worker: Extract context, start process span\n  Worker->>SQL: Query with traceparent comment\n  Run-->>Trace: Export spans\n  Worker-->>Trace: Export spans\n  SQL-->>Trace: Send query plan trace\n`​``\n\n| Hop | Carrier | Design rule |\n| :--- | :--- | :--- |\n| Client to [Cloud Run](../entities/Cloud%20Run.md) | HTTP `traceparent` header | Server instrumentation extracts the context and starts a server span. Cloud Run also records its own request spans, sampled at no more than 0.1 requests per second for each instance.[^run-tracing] |\n| [Cloud Run](../entities/Cloud%20Run.md) to [Pub/Sub](../entities/Cloud%20PubSub.md) | Message attribute | The publisher injects the context into a message attribute. Pub/Sub client libraries do this when tracing is enabled, using an attribute with the `googclient_` prefix.[^pubsub-otel-tracing] |\n| [Pub/Sub](../entities/Cloud%20PubSub.md) to consumer | Message attribute | The consumer extracts the creation context and starts a process span that links to it.[^otel-messaging-spans] |\n| Consumer to [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Client span and SQL comment | Database instrumentation starts a client span. Sqlcommenter adds `traceparent` to the statement as a comment, and query insights can then show the query inside the application trace.[^sql-query-insights] |\n| Every hop to logs | Structured log fields | Each service writes the trace and span identifiers into its log entries so they are linked to the trace.[^trace-log-link] |\n\n## Parent or Link Across the Queue\n\nThe messaging conventions use span links as the default way to correlate producers and consumers. A span can have only one parent, so links are the only structure that also works for batches and for several consumers of one message. When a handler processes a single message, the process span may instead use the creation context as its parent, which gives one continuous trace.[^otel-messaging-spans]\n\n- **Single-message handlers**: Use the creation context as the parent. The trace reads top to bottom from the HTTP request to the database write.\n- **Batch consumers**: Start one span for the batch and add a link for each message.\n- **Redeliveries**: Each delivery attempt starts a new process span tied to the same creation context. Retries and dead-lettering in [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) then appear as repeated spans instead of disappearing.\n\n## Sampling\n\n- **Decide once, at the edge**: Head sampling makes the decision as early as possible, without inspecting the whole trace.[^otel-sampling] Downstream services should follow the sampled flag they receive, so a trace is either complete or absent.\n- **Do not rely on platform spans alone**: Because Cloud Run limits the rate of the request spans it records, application-side sampling is what determines coverage for high-volume services.[^run-tracing]\n- **Keep errors visible**: Head sampling cannot guarantee that every failing trace is kept. Use tail sampling in a collector where that matters.[^otel-sampling]\n\n## Implementation Notes\n\n- **One propagator everywhere**: Configure W3C trace context in every service. Mixed propagators break the chain at the first boundary.\n- **Keyless export**: Exporters authenticate with the identity attached to the workload, which needs the Cloud Trace agent role.[^pubsub-otel-tracing] No key file is involved, in line with [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Name the revision**: Add the service name and the Cloud Run revision as resource attributes so canary traffic can be compared in [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Keep payloads out**: Put identifiers in span attributes, never message bodies, credentials, or personal data.\n- **Test the chain**: Send one synthetic request and confirm that a single trace contains the server span, the publish span, the process span, and the database client span.\n\n## Trade-offs\n\n- **Instrumentation coverage varies**: Sqlcommenter supports specific frameworks and drivers. Statements issued outside them carry no trace comment.[^sql-query-insights]\n- **Long gaps stretch traces**: A message that waits in a backlog makes a parent-child trace very long. Links keep producer and consumer traces separate and still navigable.\n- **Older services need an update**: A service that only understands `X-Cloud-Trace-Context` should be changed to prefer `traceparent`.[^cloud-trace-context]\n\n## Related Notes\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) sets the goal this pattern meets: one trace from the client request to the warehouse write.\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery paths that carry the context.\n- [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) uses the trace to explain retries.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) uses per-revision traces as rollout evidence.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) requires one end-to-end trace before launch.",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 185.37,
-       "y": 336.71,
-       "z": 75.33
-     },
-     {
-       "id": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "label": "Partition Filter Enforcement Guardrail",
-       "baseName": "Partition Filter Enforcement Guardrail",
-       "group": "pattern",
-       "color": "#FBBC04",
-       "badge": "Pattern",
-       "type": "pattern",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/data",
-         "pattern/governance",
-         "bigquery/partitioning"
-       ],
-       "aliases": [],
-       "inDegree": 10,
-       "outDegree": 6,
-       "degree": 16,
-       "pagerank": 0.5322,
-       "isOrphan": false,
-       "excerpt": "Setting on a partitioned BigQuery table makes the engine reject any query that has no usable filter on the partitioning column. The guardrail turns a team convention (\"always filter by date\") into a rule that is enforced at query time. Partitioning helps only ...",
-       "markdown": "# Partition Filter Enforcement Guardrail\n\nSetting `require_partition_filter` on a partitioned [BigQuery](../entities/BigQuery.md) table makes the engine reject any query that has no usable filter on the partitioning column. The guardrail turns a team convention (\"always filter by date\") into a rule that is enforced at query time.\n\n## Problem\n\n- **Partitioning helps only when queries use it**: A query without a predicate on the partitioning column reads every partition, however well the table is laid out.\n- **Regressions are silent**: A dashboard, a scheduled query, or an ad hoc exploration can drop the date filter and still return correct results, only slower and over far more data.\n- **Review does not scale**: Code review catches some unfiltered queries in pipelines. It never sees queries typed into a console or generated by a tool.\n\n## Solution\n\nEnable the option when the table is created:[^bq-create-partitioned]\n\n`​``sql\nCREATE TABLE analytics.events\n(\n  event_id   STRING    NOT NULL,\n  event_ts   TIMESTAMP NOT NULL,\n  tenant_id  STRING    NOT NULL,\n  event_type STRING    NOT NULL,\n  session_id STRING,\n  payload    JSON\n)\nPARTITION BY DATE(event_ts)\nCLUSTER BY tenant_id, event_type\nOPTIONS (\n  require_partition_filter = TRUE,\n  partition_expiration_days = 400\n);\n`​``\n\nOr add it to an existing partitioned table:[^bq-manage-partitioned]\n\n`​``sql\nALTER TABLE analytics.events\nSET OPTIONS (require_partition_filter = TRUE);\n`​``\n\nAfter that, a query with no qualifying predicate fails with an error stating that the table cannot be queried without a filter that can be used for partition elimination. The requirement also applies to views and materialized views that reference the table.[^bq-query-partitioned]\n\n## What Counts as a Filter\n\nEvery query must include at least one predicate that references only the partitioning column.[^bq-manage-partitioned] For ingestion-time partitioned tables, the predicate uses the `_PARTITIONTIME` or `_PARTITIONDATE` pseudocolumn.[^bq-query-partitioned]\n\n| Predicate on `analytics.events` | Outcome |\n| :--- | :--- |\n| `WHERE event_ts >= TIMESTAMP('[..]')` | Accepted. Only matching partitions are read. |\n| `WHERE event_ts >= TIMESTAMP('[..]') AND tenant_id = 'tenant-042'` | Accepted. Clustering narrows the read further. |\n| `WHERE tenant_id = 'tenant-042'` | Rejected. No predicate on the partitioning column. |\n| `WHERE event_ts >= TIMESTAMP('[..]') OR tenant_id = 'tenant-042'` | Rejected. The predicate does not reference only the partitioning column. |\n\n## Why It Contradicts the Legacy Layout\n\n[Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) treats a full table scan as the normal access path: there is no partitioning column, so every reader scans the whole history. This guardrail takes the opposite position and makes an unfiltered scan an error. The two cannot be applied to the same table, which is why the relationship is recorded as a contradiction rather than a refinement.\n\nMoving from one to the other is a migration, not a setting. [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records the route taken for the legacy table in this vault:\n\n- **Rebuild the table as partitioned and clustered**, with the option set, following [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md).\n- **Backfill history** into the new table and point writers at it.\n- **Repoint readers through a compatibility view**. Because the requirement also applies to views, each query through the view now has to carry a date filter.\n- **Retire the legacy table** once the row counts of the two tables match.\n\n## Rollout on Existing Tables\n\n- **Inventory**: List base tables that do not yet have the option, using the `TABLE_OPTIONS` view.[^bq-table-options]\n- **Observe**: Find the queries that would start failing, using the job history that [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) already reads.\n- **Enforce**: Apply the `ALTER TABLE` statement table by table, starting with the largest.\n- **Retain**: Add `partition_expiration_days` so old partitions are removed automatically.[^bq-manage-partitioned]\n\n`​``sql\nSELECT\n  t.table_schema,\n  t.table_name\nFROM\n  analytics.INFORMATION_SCHEMA.TABLES AS t\nLEFT JOIN\n  analytics.INFORMATION_SCHEMA.TABLE_OPTIONS AS o\n  ON o.table_schema = t.table_schema\n  AND o.table_name = t.table_name\n  AND o.option_name = 'require_partition_filter'\nWHERE\n  t.table_type = 'BASE TABLE'\n  AND COALESCE(o.option_value, 'false') != 'true'\nORDER BY\n  t.table_name;\n`​``\n\n## Trade-offs\n\n- **A filter is required, a narrow filter is not**: `WHERE event_ts > TIMESTAMP('1970-01-01')` satisfies the rule and still reads everything. Pair the guardrail with [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) to see how much each query actually scans. The governance notes add a second limit for the same reason: scheduled queries and dashboard connections set a maximum bytes billed value, so an over-wide query fails instead of running.\n- **Existing queries break at once**: Turning the option on fails every unfiltered reader immediately. Stage the change and announce it.\n- **Small or short-lived tables may not need it**: Reference tables that are read in full by design can leave the option off. Whether a short-lived sandbox dataset needs the rule is an open item in the governance notes.\n- **Full-history jobs stay possible**: A backfill or training job can pass an explicit wide range. The intent is then visible in the SQL instead of implied by omission.\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) defines the layout this guardrail protects.\n- [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures whether queries prune in practice.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records the rule that every partitioned table in the `analytics` dataset sets this option.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) lists the guardrail as a launch gate.",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 149.08,
-       "y": 384.58,
-       "z": 81.16
-     },
-     {
-       "id": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "label": "Revision Traffic Splitting and Canary Rollback",
-       "baseName": "Revision Traffic Splitting and Canary Rollback",
-       "group": "pattern",
-       "color": "#FBBC04",
-       "badge": "Pattern",
-       "type": "pattern",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "gcp/compute",
-         "pattern/release-engineering",
-         "architecture/serverless"
-       ],
-       "aliases": [],
-       "inDegree": 10,
-       "outDegree": 9,
-       "degree": 19,
-       "pagerank": 0.4245,
-       "isOrphan": false,
-       "excerpt": "Every deployment to Cloud Run creates a new revision. This pattern releases that revision with no traffic, shifts a small share of requests to it, and moves forward only while health signals stay inside the service level objective. Rolling back is a routing ch...",
-       "markdown": "# Revision Traffic Splitting and Canary Rollback\n\nEvery deployment to [Cloud Run](../entities/Cloud%20Run.md) creates a new revision. This pattern releases that revision with no traffic, shifts a small share of requests to it, and moves forward only while health signals stay inside the service-level objective. Rolling back is a routing change, not a rebuild.\n\n## Problem\n\n- **All-at-once releases expose every user**: A regression that reaches 100 percent of traffic immediately becomes an incident.\n- **Probes prove readiness, not correctness**: Startup, liveness, and readiness probes tell Cloud Run when an instance can start, must restart, or should receive traffic.[^run-health-checks] They do not show whether the new code returns more errors or responds more slowly under real requests.\n- **Slow rollbacks extend incidents**: A rollback that needs a new build and deploy takes minutes that a routing change does not.\n\n## Solution\n\n`​``mermaid\nflowchart TD\n  Deploy[Deploy revision with no traffic] --> Smoke{Smoke test on tag URL passes?}\n  Smoke -->|No| Stop[Stop and fix forward]\n  Smoke -->|Yes| Canary[Shift 5 percent to canary]\n  Canary --> Gate{Error ratio and latency within SLO?}\n  Gate -->|Yes| Promote[Step to 25, 50, then 100 percent]\n  Gate -->|No| Rollback[Route 100 percent to stable revision]\n`​``\n\n- **Deploy dark**: Deploy with `--no-traffic` and a tag. The tag gives the revision its own URL, so it can be tested directly without serving production requests.[^run-rollouts]\n- **Shift a small share**: Assign a low percentage, for example 5 percent, to the tagged revision. Changing the split does not require a redeploy.[^run-rollouts]\n- **Hold at the gate**: Keep the split for a fixed observation window and compare the canary with the stable revision. The rollout in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) holds each step for 15 minutes and watches the error rate and the 95th percentile latency of the new revision.\n- **Promote in steps**: Repeat the gate at each increment until the canary serves all traffic.\n- **Roll back by routing**: Send 100 percent of traffic to the previous revision by name. Requests already in flight are not dropped during the change.[^run-rollouts]\n\n`​``bash\n# 1. Deploy the candidate without traffic and tag it for smoke tests.\ngcloud run deploy events-ingest --image IMAGE_URL --no-traffic --tag canary\n\n# 2. Send 5 percent of requests to the tagged revision.\ngcloud run services update-traffic events-ingest --to-tags canary=5\n\n# 3a. Promote after the gate passes.\ngcloud run services update-traffic events-ingest --to-tags canary=100\n\n# 3b. Or roll back to the last known good revision.\ngcloud run services update-traffic events-ingest --to-revisions STABLE_REVISION=100\n`​``\n\n## Health Gate\n\n| Signal | Where it comes from | Example rollback trigger |\n| :--- | :--- | :--- |\n| Instance readiness | Startup and readiness probes on the revision[^run-health-checks] | The revision never becomes ready, or instances keep leaving rotation |\n| Server error ratio | Request count for the `cloud_run_revision` resource, compared per revision[^run-monitoring] | The canary error ratio exceeds the stable revision by an agreed margin |\n| Latency | Request latencies for the same resource[^run-monitoring] | The canary 95th percentile crosses the objective |\n| Error budget | The service-level objective and its error budget in service monitoring[^slo-monitoring] | The budget is consumed faster than the agreed rate during the rollout |\n| Downstream pressure | Connection counts on [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) and backlog age on [Pub/Sub](../entities/Cloud%20PubSub.md) | Either grows only after the traffic shift |\n\nThe margins and window lengths are team decisions derived from the service's own objective. They are not platform defaults.\n\n## Automating the Gate\n\nCloud Deploy can run the same sequence as a pipeline. Its canary strategy creates one phase per percentage increment plus a final stable phase, lets Cloud Run split traffic between the old and new revisions, and can run a verify job in each phase.[^deploy-canary] Keep the manual commands above documented as the break-glass path.\n\n## Preconditions and Trade-offs\n\n- **Schema changes must be backward compatible**: Both revisions run at the same time against the same [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) database. Add columns first, switch readers and writers, and remove old columns in a later release.\n- **Handlers must be idempotent**: A request or event retried during a rollback may be handled by either revision. [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) makes that safe.\n- **The split is per request**: One user can reach both revisions during a rollout, so responses must stay compatible. Session affinity changes how the split behaves and should be tested on purpose.[^run-rollouts]\n- **Low traffic weakens the signal**: A 5 percent share of a few requests per minute says little. Lengthen the window or drive synthetic requests at the tag URL.\n- **Traces need the revision name**: Record the `K_REVISION` environment variable as a resource attribute so canary spans can be filtered, as described in [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Related Notes\n\n- [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) explains revisions and request-driven scaling.\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) is the source of the four-step rollout used as the example here.\n- [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) compares this rollout model with Kubernetes rolling updates.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) requires a tested rollback before launch.",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 71.55,
-       "y": 64.0,
-       "z": 4.6
-     },
-     {
-       "id": "wiki/patterns/index.md",
-       "label": "Architectural Patterns",
-       "baseName": "index",
-       "group": "anchor",
-       "color": "#EA4335",
-       "badge": "Anchor",
-       "type": "anchor",
-       "status": "stable",
-       "updated": "",
-       "tags": [],
-       "aliases": [],
-       "inDegree": 1,
-       "outDegree": 6,
-       "degree": 7,
-       "pagerank": 0.0188,
-       "isOrphan": false,
-       "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). Idempotent Event Consumer and Dead Letter Queue: Pair a deduplication key with a dead letter topic so at least once Pub/Sub delivery produces exactly one durable effect in Cloud SQL for Postgre...",
-       "markdown": "# Architectural Patterns\n\nOKF v0.3 subdirectory index for `wiki/patterns/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md): Pair a deduplication key with a dead-letter topic so at-least-once Pub/Sub delivery produces exactly one durable effect in Cloud SQL for PostgreSQL or BigQuery.\n- [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md): Carry one W3C traceparent context from the first HTTP request through Cloud Run, across Pub/Sub, and into Cloud SQL for PostgreSQL so a single trace shows the whole path of an event.\n- [Partition Filter Enforcement Guardrail](Partition%20Filter%20Enforcement%20Guardrail.md): Set require_partition_filter on large partitioned BigQuery tables so the engine rejects any query that cannot prune partitions.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md): Release each Cloud Run revision with no traffic, shift requests to it in small steps, and return to the last good revision when health signals leave the service-level objective.\n",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -128.29,
-       "y": 86.13,
-       "z": -101.99
-     },
-     {
-       "id": "raw/bigquery-governance-notes.md",
-       "label": "BigQuery Governance Notes",
-       "baseName": "bigquery-governance-notes",
-       "group": "raw",
-       "color": "#5F6368",
-       "badge": "Raw",
-       "type": "raw-source",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "raw/working-notes",
-         "gcp/bigquery",
-         "governance/data"
-       ],
-       "aliases": [],
-       "inDegree": 3,
-       "outDegree": 0,
-       "degree": 3,
-       "pagerank": 0.0677,
-       "isOrphan": false,
-       "excerpt": "Illustrative sample source for the starter vault. The dataset names, table names, team names, and thresholds are fictional. Field Value : : Document type Working notes from a governance review Authoring team Data platform team Review state Agreed, pending roll...",
-       "markdown": "# BigQuery Governance Notes\n\n> Illustrative sample source for the starter vault. The dataset names, table names, team names, and thresholds are fictional.\n\n| Field | Value |\n| :--- | :--- |\n| Document type | Working notes from a governance review |\n| Authoring team | Data platform team |\n| Review state | Agreed, pending rollout |\n| Scope | Datasets `analytics`, `staging`, and `sandbox` in the analytics project |\n\n## 1. Why This Review Happened\n\nTwo symptoms triggered the review. Dashboard queries against the event history had become slow and read far more data than their date filters implied. And nobody could say with confidence who was allowed to read user-level columns. Both trace back to the same table.\n\n## 2. Finding: The Legacy Daily Batch Table\n\n`analytics.events_daily_batch` is an unpartitioned table that a batch load appends to once a night. It has grown for three years. Because it has neither partitions nor clustering, a query that asks for yesterday reads the same bytes as a query that asks for everything.\n\n**Decision:** the table is deprecated. `analytics.events`, partitioned by day and fed by the streaming pipeline, replaces it.\n\nRetirement steps:\n\n1. Backfill history into `analytics.events` with an `INSERT ... SELECT` from the legacy table.\n2. Repoint dashboards to a compatibility view, `analytics.events_daily_batch_v`, that selects from the new table. Readers move without rewriting every query, but each query now has to carry a date filter.\n3. Run both tables side by side for 30 days and compare daily row counts.\n4. Stop the nightly load, then delete the legacy table.\n\n## 3. Table Layout Rules\n\n- **R1.** Any table in `analytics` that holds events or facts is partitioned on the date or timestamp column that queries filter by most often. Daily granularity is the default. Hourly granularity is allowed only when queries routinely target a few hours of data.[^bq-partitioned-tables]\n- **R2.** Tables are clustered on up to four columns, ordered from the most frequently filtered to the least. For event tables that is `tenant_id`, then `event_type`.[^bq-clustered-tables]\n- **R3.** Every partitioned table in `analytics` sets `require_partition_filter`. A query that omits a filter on the partitioning column fails with an error and does not scan the table.[^bq-query-partitioned]\n- **R4.** Raw event partitions expire after 400 days.[^bq-manage-partitioned] Tables in `sandbox` expire after 7 days through the dataset's default table expiration.\n\n## 4. Scan Guardrails\n\n- **R5.** Scheduled queries and dashboard connections set a maximum bytes billed value. A query that would read more than the limit fails and does not run.\n- **R6.** The project sets a daily query usage quota at project level and a second one per user.[^bq-custom-quotas]\n- **R7.** A pruning check runs weekly. It reads `INFORMATION_SCHEMA.JOBS` for the last 7 days, finds the queries that referenced `analytics.events`, and lists the jobs with the highest bytes processed together with the submitting user. The view keeps job history for 180 days, so the same check can also produce a trend line.[^bq-jobs-view]\n\n## 5. Access Control\n\n- **R8.** Access is granted to groups at dataset level, never to individuals at table level. Analysts get read access to `analytics`. Only pipeline service accounts can write.\n- **R9.** Columns that identify a person (`user_id`, `ip_address`, `email`) carry policy tags. Only members of the privacy-reviewed group can read them. Everyone else can still query the remaining columns.[^bq-column-security]\n- **R10.** Tenant-facing reports read through row-level access policies that filter on `tenant_id`.[^bq-row-security]\n- **R11.** Pipelines authenticate with the service identity attached to their runtime. Service account keys are not issued for warehouse access.\n\n## 6. Attribution\n\n- **R12.** Datasets and query jobs carry `team`, `env`, and `data_domain` labels, so usage in the job history can be grouped by owner.\n\n## 7. Open Items\n\n1. Should the pruning check fail a deployment when a new scheduled query scans more than an agreed number of partitions, or should it only report?\n2. Does `sandbox` need the partition filter rule, given its 7-day expiry?\n3. Who owns the policy tag taxonomy once the privacy review group is formed?",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": -75.56,
-       "y": -80.38,
-       "z": -213.4
-     },
-     {
-       "id": "raw/event-analytics-design-brief.md",
-       "label": "Event Analytics Platform Design Brief",
-       "baseName": "event-analytics-design-brief",
-       "group": "raw",
-       "color": "#5F6368",
-       "badge": "Raw",
-       "type": "raw-source",
-       "status": "stable",
-       "updated": "",
-       "tags": [
-         "raw/design-brief",
-         "gcp/architecture",
-         "architecture/event-driven"
-       ],
-       "aliases": [],
-       "inDegree": 3,
-       "outDegree": 0,
-       "degree": 3,
-       "pagerank": 0.0665,
-       "isOrphan": false,
-       "excerpt": "Illustrative sample source for the starter vault. The platform, the team names, and every figure are fictional. They exist only to give the compiled wiki notes something concrete to cite. Field Value : : Document type Design brief, pre implementation Authoring...",
-       "markdown": "# Event Analytics Platform Design Brief\n\n> Illustrative sample source for the starter vault. The platform, the team names, and every figure are fictional. They exist only to give the compiled wiki notes something concrete to cite.\n\n| Field | Value |\n| :--- | :--- |\n| Document type | Design brief, pre-implementation |\n| Authoring team | Cloud platform team |\n| Review state | Accepted for build |\n| Scope | Ingestion, delivery, enrichment, and analytical storage for product events |\n\n## 1. Context\n\nProduct teams emit page-view, cart, and order events from web and mobile clients. Today a nightly batch job copies those events into the warehouse, so dashboards run a day behind and each load appends to one large unpartitioned table. Analysts filter almost every query by date and tenant, yet each query reads the whole table.\n\nThis brief proposes a streaming path that makes an event queryable within a minute of arrival, and a storage layout where the data a query reads is proportional to the time range it asks for.\n\n## 2. Goals\n\n| ID | Goal | Target |\n| :--- | :--- | :--- |\n| G1 | Freshness | 95th percentile under 60 seconds from an accepted HTTP request to a queryable row |\n| G2 | Durability | No event lost once the ingest API has returned a success status |\n| G3 | Burst tolerance | Sustain 5,000 events per second and absorb 10x bursts lasting up to 15 minutes |\n| G4 | Bounded duplicates | At-least-once delivery end to end, with duplicates removable by `event_id` |\n| G5 | Keyless identity | No exported service account keys anywhere on the path |\n| G6 | Traceability | One trace from the client request through to the warehouse write |\n\nNon-goals: sub-second analytics, multi-region active-active serving, and replacing the transactional order database.\n\n## 3. Proposed Architecture\n\n`​``mermaid\nflowchart LR\n  Clients[\"Web and mobile clients\"] --> Ingest[\"Ingest API (Cloud Run)\"]\n  Ingest --> Topic[(\"Pub/Sub topic events-raw\")]\n  Topic -->|push| Loader[\"Loader (Cloud Run)\"]\n  Topic -->|pull| Sessionizer[\"Sessionizer (GKE Autopilot)\"]\n  Loader --> Events[(\"BigQuery analytics.events\")]\n  Sessionizer --> Sessions[(\"BigQuery analytics.sessions\")]\n  Loader --> Ledger[(\"Cloud SQL processed_events\")]\n  Topic -.->|5 failed deliveries| DeadLetter[(\"Dead-letter topic\")]\n`​``\n\n### 3.1 Ingest API on Cloud Run\n\nA stateless HTTP service, `events-ingest`, validates each payload against the registered event schema, assigns an `event_id` when the client did not send one, and publishes the message to the `events-raw` topic. It returns a success status only after Pub/Sub has acknowledged the publish call. That ordering is what makes G2 hold. Pub/Sub decouples the service that produces a message from the services that process it,[^pubsub-overview] so once a publish is acknowledged the event no longer depends on the ingest instance staying alive.\n\nThe service scales on request concurrency. Two instances stay warm during business hours to keep cold starts out of the freshness target, and the service scales to zero overnight.\n\n### 3.2 Delivery through Pub/Sub\n\nOne topic feeds two subscriptions:\n\n- `loader-push` is a push subscription. Pub/Sub delivers each message as an HTTP request to the loader and authenticates that request, so the loader can stay private and reject unauthenticated traffic.[^run-pubsub-tutorial]\n- `sessionizer-pull` is a pull subscription with message ordering enabled. The ingest API sets the ordering key to the session ID so that the events of one session arrive in the order they were published.[^pubsub-ordering]\n\nBoth subscriptions forward a message to the `events-dead-letter` topic after five failed delivery attempts, so a single malformed event can neither block the stream nor retry forever.[^pubsub-dead-letter] A separate subscription on the dead-letter topic keeps those messages for inspection and replay.\n\n### 3.3 Loader on Cloud Run\n\nThe loader converts each pushed message into a row and appends it to `analytics.events` through the BigQuery Storage Write API. It answers with a success status only after the append succeeds. Any other response makes Pub/Sub deliver the message again.\n\nBecause delivery is at-least-once, the loader treats `event_id` as an idempotency key and keeps a `processed_events` ledger in Cloud SQL for PostgreSQL with a primary key on `event_id`. For every delivery it:\n\n1. Looks up the `event_id` in the ledger. If the ID is present, it acknowledges the message and stops.\n2. Appends the row to BigQuery.\n3. Inserts the `event_id` into the ledger.\n4. Returns a success status, which acknowledges the message.\n\nA crash between steps 2 and 3 can still produce a duplicate row. The team accepts that window. Consumers that need exact counts read through a view that keeps one row per `event_id`.\n\n### 3.4 Sessionizer on GKE Autopilot\n\nThe sessionizer groups events into sessions that close after 30 minutes of inactivity and writes one row per closed session to `analytics.sessions`. It holds open sessions in memory, keeps a long-lived streaming pull connection, and scales on subscription backlog instead of HTTP request rate. Those three properties fit a Kubernetes Deployment better than a request-driven service, so it runs on a GKE Autopilot cluster.\n\n### 3.5 Analytical Storage in BigQuery\n\n`analytics.events` is partitioned by day on `event_ts` and clustered by `tenant_id`, then `event_type`. Queries must filter on the partitioning column, and partitions expire after 400 days. A query that filters on a date range then reads only the matching partitions and skips the rest of the table.[^bq-partitioned-tables]\n\n### 3.6 Identity\n\nEvery service runs as its own service account and holds only the roles it needs. The ingest API can publish to one topic. The loader can append to one dataset and connect to one database. No service account keys are created:\n\n- Cloud Run services use the service identity attached to the service.\n- Pods on GKE use Workload Identity Federation for GKE.\n- The loader signs in to PostgreSQL with IAM database authentication.\n- The deployment pipeline exchanges its own OIDC token for short-lived Google Cloud credentials through Workload Identity Federation.[^iam-wif]\n\n### 3.7 Rollout\n\nEach Cloud Run deployment creates a new revision that receives no traffic at first. Traffic then moves in four steps (5, 25, 50, and 100 percent) with a 15-minute hold at each step. If the error rate or the 95th percentile latency of the new revision breaches its objective during a hold, all traffic returns to the previous revision.[^run-rollouts]\n\n### 3.8 Observability\n\nAll three services are instrumented with OpenTelemetry and export spans to Cloud Trace. The ingest API starts a trace for every request and copies the W3C trace context into the Pub/Sub message attributes. The loader and the sessionizer continue that trace when they process the message, so a single trace shows the HTTP request, the publish, the delivery, and the warehouse write.\n\n## 4. Runtime Decision\n\n| Component | Runtime | Deciding factors |\n| :--- | :--- | :--- |\n| Ingest API | Cloud Run | Stateless, request-driven, bursty, benefits from scaling to zero |\n| Loader | Cloud Run | Stateless, one push request per message, scales with delivery rate |\n| Sessionizer | GKE Autopilot | In-memory state, streaming pull, backlog-based autoscaling |\n\nThe rule the team adopted: start on Cloud Run, and move a component to GKE Autopilot only when it needs something Cloud Run does not offer for that workload shape.\n\n## 5. Risks and Open Questions\n\n1. **Connection pressure on PostgreSQL.** A burst can add many loader instances at once, and each one holds database connections. The loader caps its maximum instance count and uses a small connection pool per instance.\n2. **Hot ordering keys.** Publish throughput per ordering key is limited, so one runaway session could lag behind. Session IDs should spread load evenly, but this needs a load test.\n3. **Exactly-once delivery.** Pub/Sub offers exactly-once delivery on pull subscriptions. The team will evaluate whether enabling it for the sessionizer removes the need for application-level deduplication there.\n4. **BigQuery subscription.** A subscription that writes straight to a BigQuery table could replace the loader for the raw table. It was set aside for now because the loader also validates and reshapes payloads.\n5. **Cloud Run worker pools.** Cloud Run also has a worker pool resource type for pull-based background work.[^run-overview] It was not evaluated for this brief. If it meets the sessionizer's state and scaling needs, the runtime decision in section 4 should be revisited.",
-       "sourcePlane": "local_vault",
-       "canPromoteToAce": false,
-       "ceRelPath": "",
-       "remotePublished": false,
-       "remoteConceptId": "",
-       "remoteConceptUid": "",
-       "remoteCohort": "",
-       "remoteRevision": 0,
-       "remotePublishedAt": "",
-       "products": [],
-       "layer": "L1",
-       "authorId": "",
-       "driveUrl": "",
-       "x": 206.56,
-       "y": -344.57,
-       "z": -131.73
-     }
-   ],
-   "edges": [
-     {
-       "source": "index.md",
-       "target": "purpose.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "log.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "raw/event-analytics-design-brief.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "raw/bigquery-governance-notes.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/entities/Google Kubernetes Engine.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/concepts/GKE Autopilot.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "index.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "purpose.md",
-       "target": "raw/event-analytics-design-brief.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "purpose.md",
-       "target": "raw/bigquery-governance-notes.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "purpose.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "purpose.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "purpose.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "purpose.md",
-       "target": "index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "purpose.md",
-       "target": "log.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/index.md",
-       "target": "index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/index.md",
-       "target": "wiki/concepts/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/index.md",
-       "target": "wiki/entities/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/index.md",
-       "target": "wiki/patterns/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/index.md",
-       "target": "wiki/sources/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/index.md",
-       "target": "wiki/synthesis/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "type": "CORROBORATES",
-       "color": "#34A853"
-     },
-     {
-       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "type": "CORROBORATES",
-       "color": "#34A853"
-     },
-     {
-       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "EXTENDS",
-       "color": "#00ACC1"
-     },
-     {
-       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "target": "raw/bigquery-governance-notes.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "CORROBORATES",
-       "color": "#34A853"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "CORROBORATES",
-       "color": "#34A853"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "type": "CORROBORATES",
-       "color": "#34A853"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "raw/event-analytics-design-brief.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/concepts/GKE Autopilot.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/entities/Google Kubernetes Engine.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/index.md",
-       "target": "index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/index.md",
-       "target": "wiki/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/index.md",
-       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/sources/index.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/BigQuery.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud PubSub.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Cloud PubSub.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Cloud PubSub.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Cloud PubSub.md",
-       "target": "wiki/entities/Google Kubernetes Engine.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud PubSub.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud PubSub.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud PubSub.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud PubSub.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud PubSub.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud PubSub.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/entities/Google Kubernetes Engine.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud Run.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "target": "wiki/entities/Google Kubernetes Engine.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/concepts/GKE Autopilot.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "EXTENDS",
-       "color": "#00ACC1"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/Google Kubernetes Engine.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/index.md",
-       "target": "index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/index.md",
-       "target": "wiki/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/index.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/index.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/index.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/index.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/entities/index.md",
-       "target": "wiki/entities/Google Kubernetes Engine.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "type": "CORROBORATES",
-       "color": "#34A853"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "type": "CORROBORATES",
-       "color": "#34A853"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "type": "EXTENDS",
-       "color": "#00ACC1"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "type": "SUPERSEDES",
-       "color": "#FBBC04"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/concepts/GKE Autopilot.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "target": "wiki/concepts/GKE Autopilot.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/GKE Autopilot.md",
-       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/concepts/GKE Autopilot.md",
-       "target": "wiki/entities/Google Kubernetes Engine.md",
-       "type": "EXTENDS",
-       "color": "#00ACC1"
-     },
-     {
-       "source": "wiki/concepts/GKE Autopilot.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/GKE Autopilot.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/GKE Autopilot.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/GKE Autopilot.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/GKE Autopilot.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/GKE Autopilot.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "type": "SUPERSEDES",
-       "color": "#FBBC04"
-     },
-     {
-       "source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Workload Identity Federation.md",
-       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/concepts/Workload Identity Federation.md",
-       "target": "wiki/concepts/GKE Autopilot.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/concepts/Workload Identity Federation.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Workload Identity Federation.md",
-       "target": "wiki/entities/Google Kubernetes Engine.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Workload Identity Federation.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Workload Identity Federation.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/Workload Identity Federation.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/index.md",
-       "target": "index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/index.md",
-       "target": "wiki/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/index.md",
-       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/index.md",
-       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/index.md",
-       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/index.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/index.md",
-       "target": "wiki/concepts/GKE Autopilot.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/index.md",
-       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/concepts/index.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/concepts/GKE Autopilot.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "EXTENDS",
-       "color": "#00ACC1"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/entities/Google Kubernetes Engine.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/concepts/GKE Autopilot.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/entities/Google Kubernetes Engine.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "EXTENDS",
-       "color": "#00ACC1"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/index.md",
-       "target": "index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/index.md",
-       "target": "wiki/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/index.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/index.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/synthesis/index.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "EXTENDS",
-       "color": "#00ACC1"
-     },
-     {
-       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "target": "wiki/concepts/Workload Identity Federation.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
-       "type": "CORROBORATES",
-       "color": "#34A853"
-     },
-     {
-       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
-       "type": "CONTRADICTS",
-       "color": "#EA4335"
-     },
-     {
-       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "target": "wiki/entities/BigQuery.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "COMPLEMENTS",
-       "color": "#4285F4"
-     },
-     {
-       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
-       "type": "EXTENDS",
-       "color": "#00ACC1"
-     },
-     {
-       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "target": "wiki/entities/Cloud Run.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "target": "wiki/entities/Cloud PubSub.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
-       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/index.md",
-       "target": "index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/index.md",
-       "target": "wiki/index.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/index.md",
-       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/index.md",
-       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/index.md",
-       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
-       "type": "LINKS_TO",
-       "color": "#94a3b8"
-     },
-     {
-       "source": "wiki/patterns/index.md",
-       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "id": "raw/bigquery-governance-notes.md",
+       "label": "BigQuery Governance Notes",
+       "baseName": "bigquery-governance-notes",
+       "group": "raw",
+       "color": "#5F6368",
+       "badge": "Raw",
+       "type": "raw-source",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "raw/working-notes",
+         "gcp/bigquery",
+         "governance/data"
+       ],
+       "aliases": [],
+       "inDegree": 3,
+       "outDegree": 0,
+       "degree": 3,
+       "pagerank": 0.0677,
+       "isOrphan": false,
+       "excerpt": "Illustrative sample source for the starter vault. The dataset names, table names, team names, and thresholds are fictional. Field Value : : Document type Working notes from a governance review Authoring team Data platform team Review state Agreed, pending roll...",
+       "markdown": "# BigQuery Governance Notes\n\n> Illustrative sample source for the starter vault. The dataset names, table names, team names, and thresholds are fictional.\n\n| Field | Value |\n| :--- | :--- |\n| Document type | Working notes from a governance review |\n| Authoring team | Data platform team |\n| Review state | Agreed, pending rollout |\n| Scope | Datasets `analytics`, `staging`, and `sandbox` in the analytics project |\n\n## 1. Why This Review Happened\n\nTwo symptoms triggered the review. Dashboard queries against the event history had become slow and read far more data than their date filters implied. And nobody could say with confidence who was allowed to read user-level columns. Both trace back to the same table.\n\n## 2. Finding: The Legacy Daily Batch Table\n\n`analytics.events_daily_batch` is an unpartitioned table that a batch load appends to once a night. It has grown for three years. Because it has neither partitions nor clustering, a query that asks for yesterday reads the same bytes as a query that asks for everything.\n\n**Decision:** the table is deprecated. `analytics.events`, partitioned by day and fed by the streaming pipeline, replaces it.\n\nRetirement steps:\n\n1. Backfill history into `analytics.events` with an `INSERT ... SELECT` from the legacy table.\n2. Repoint dashboards to a compatibility view, `analytics.events_daily_batch_v`, that selects from the new table. Readers move without rewriting every query, but each query now has to carry a date filter.\n3. Run both tables side by side for 30 days and compare daily row counts.\n4. Stop the nightly load, then delete the legacy table.\n\n## 3. Table Layout Rules\n\n- **R1.** Any table in `analytics` that holds events or facts is partitioned on the date or timestamp column that queries filter by most often. Daily granularity is the default. Hourly granularity is allowed only when queries routinely target a few hours of data.[^bq-partitioned-tables]\n- **R2.** Tables are clustered on up to four columns, ordered from the most frequently filtered to the least. For event tables that is `tenant_id`, then `event_type`.[^bq-clustered-tables]\n- **R3.** Every partitioned table in `analytics` sets `require_partition_filter`. A query that omits a filter on the partitioning column fails with an error and does not scan the table.[^bq-query-partitioned]\n- **R4.** Raw event partitions expire after 400 days.[^bq-manage-partitioned] Tables in `sandbox` expire after 7 days through the dataset's default table expiration.\n\n## 4. Scan Guardrails\n\n- **R5.** Scheduled queries and dashboard connections set a maximum bytes billed value. A query that would read more than the limit fails and does not run.\n- **R6.** The project sets a daily query usage quota at project level and a second one per user.[^bq-custom-quotas]\n- **R7.** A pruning check runs weekly. It reads `INFORMATION_SCHEMA.JOBS` for the last 7 days, finds the queries that referenced `analytics.events`, and lists the jobs with the highest bytes processed together with the submitting user. The view keeps job history for 180 days, so the same check can also produce a trend line.[^bq-jobs-view]\n\n## 5. Access Control\n\n- **R8.** Access is granted to groups at dataset level, never to individuals at table level. Analysts get read access to `analytics`. Only pipeline service accounts can write.\n- **R9.** Columns that identify a person (`user_id`, `ip_address`, `email`) carry policy tags. Only members of the privacy-reviewed group can read them. Everyone else can still query the remaining columns.[^bq-column-security]\n- **R10.** Tenant-facing reports read through row-level access policies that filter on `tenant_id`.[^bq-row-security]\n- **R11.** Pipelines authenticate with the service identity attached to their runtime. Service account keys are not issued for warehouse access.\n\n## 6. Attribution\n\n- **R12.** Datasets and query jobs carry `team`, `env`, and `data_domain` labels, so usage in the job history can be grouped by owner.\n\n## 7. Open Items\n\n1. Should the pruning check fail a deployment when a new scheduled query scans more than an agreed number of partitions, or should it only report?\n2. Does `sandbox` need the partition filter rule, given its 7-day expiry?\n3. Who owns the policy tag taxonomy once the privacy review group is formed?",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 115.05,
+       "y": -283.97,
+       "z": -213.4
+     },
+     {
+       "id": "raw/event-analytics-design-brief.md",
+       "label": "Event Analytics Platform Design Brief",
+       "baseName": "event-analytics-design-brief",
+       "group": "raw",
+       "color": "#5F6368",
+       "badge": "Raw",
+       "type": "raw-source",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "raw/design-brief",
+         "gcp/architecture",
+         "architecture/event-driven"
+       ],
+       "aliases": [],
+       "inDegree": 3,
+       "outDegree": 0,
+       "degree": 3,
+       "pagerank": 0.0665,
+       "isOrphan": false,
+       "excerpt": "Illustrative sample source for the starter vault. The platform, the team names, and every figure are fictional. They exist only to give the compiled wiki notes something concrete to cite. Field Value : : Document type Design brief, pre implementation Authoring...",
+       "markdown": "# Event Analytics Platform Design Brief\n\n> Illustrative sample source for the starter vault. The platform, the team names, and every figure are fictional. They exist only to give the compiled wiki notes something concrete to cite.\n\n| Field | Value |\n| :--- | :--- |\n| Document type | Design brief, pre-implementation |\n| Authoring team | Cloud platform team |\n| Review state | Accepted for build |\n| Scope | Ingestion, delivery, enrichment, and analytical storage for product events |\n\n## 1. Context\n\nProduct teams emit page-view, cart, and order events from web and mobile clients. Today a nightly batch job copies those events into the warehouse, so dashboards run a day behind and each load appends to one large unpartitioned table. Analysts filter almost every query by date and tenant, yet each query reads the whole table.\n\nThis brief proposes a streaming path that makes an event queryable within a minute of arrival, and a storage layout where the data a query reads is proportional to the time range it asks for.\n\n## 2. Goals\n\n| ID | Goal | Target |\n| :--- | :--- | :--- |\n| G1 | Freshness | 95th percentile under 60 seconds from an accepted HTTP request to a queryable row |\n| G2 | Durability | No event lost once the ingest API has returned a success status |\n| G3 | Burst tolerance | Sustain 5,000 events per second and absorb 10x bursts lasting up to 15 minutes |\n| G4 | Bounded duplicates | At-least-once delivery end to end, with duplicates removable by `event_id` |\n| G5 | Keyless identity | No exported service account keys anywhere on the path |\n| G6 | Traceability | One trace from the client request through to the warehouse write |\n\nNon-goals: sub-second analytics, multi-region active-active serving, and replacing the transactional order database.\n\n## 3. Proposed Architecture\n\n`​``mermaid\nflowchart LR\n  Clients[\"Web and mobile clients\"] --> Ingest[\"Ingest API (Cloud Run)\"]\n  Ingest --> Topic[(\"Pub/Sub topic events-raw\")]\n  Topic -->|push| Loader[\"Loader (Cloud Run)\"]\n  Topic -->|pull| Sessionizer[\"Sessionizer (GKE Autopilot)\"]\n  Loader --> Events[(\"BigQuery analytics.events\")]\n  Sessionizer --> Sessions[(\"BigQuery analytics.sessions\")]\n  Loader --> Ledger[(\"Cloud SQL processed_events\")]\n  Topic -.->|5 failed deliveries| DeadLetter[(\"Dead-letter topic\")]\n`​``\n\n### 3.1 Ingest API on Cloud Run\n\nA stateless HTTP service, `events-ingest`, validates each payload against the registered event schema, assigns an `event_id` when the client did not send one, and publishes the message to the `events-raw` topic. It returns a success status only after Pub/Sub has acknowledged the publish call. That ordering is what makes G2 hold. Pub/Sub decouples the service that produces a message from the services that process it,[^pubsub-overview] so once a publish is acknowledged the event no longer depends on the ingest instance staying alive.\n\nThe service scales on request concurrency. Two instances stay warm during business hours to keep cold starts out of the freshness target, and the service scales to zero overnight.\n\n### 3.2 Delivery through Pub/Sub\n\nOne topic feeds two subscriptions:\n\n- `loader-push` is a push subscription. Pub/Sub delivers each message as an HTTP request to the loader and authenticates that request, so the loader can stay private and reject unauthenticated traffic.[^run-pubsub-tutorial]\n- `sessionizer-pull` is a pull subscription with message ordering enabled. The ingest API sets the ordering key to the session ID so that the events of one session arrive in the order they were published.[^pubsub-ordering]\n\nBoth subscriptions forward a message to the `events-dead-letter` topic after five failed delivery attempts, so a single malformed event can neither block the stream nor retry forever.[^pubsub-dead-letter] A separate subscription on the dead-letter topic keeps those messages for inspection and replay.\n\n### 3.3 Loader on Cloud Run\n\nThe loader converts each pushed message into a row and appends it to `analytics.events` through the BigQuery Storage Write API. It answers with a success status only after the append succeeds. Any other response makes Pub/Sub deliver the message again.\n\nBecause delivery is at-least-once, the loader treats `event_id` as an idempotency key and keeps a `processed_events` ledger in Cloud SQL for PostgreSQL with a primary key on `event_id`. For every delivery it:\n\n1. Looks up the `event_id` in the ledger. If the ID is present, it acknowledges the message and stops.\n2. Appends the row to BigQuery.\n3. Inserts the `event_id` into the ledger.\n4. Returns a success status, which acknowledges the message.\n\nA crash between steps 2 and 3 can still produce a duplicate row. The team accepts that window. Consumers that need exact counts read through a view that keeps one row per `event_id`.\n\n### 3.4 Sessionizer on GKE Autopilot\n\nThe sessionizer groups events into sessions that close after 30 minutes of inactivity and writes one row per closed session to `analytics.sessions`. It holds open sessions in memory, keeps a long-lived streaming pull connection, and scales on subscription backlog instead of HTTP request rate. Those three properties fit a Kubernetes Deployment better than a request-driven service, so it runs on a GKE Autopilot cluster.\n\n### 3.5 Analytical Storage in BigQuery\n\n`analytics.events` is partitioned by day on `event_ts` and clustered by `tenant_id`, then `event_type`. Queries must filter on the partitioning column, and partitions expire after 400 days. A query that filters on a date range then reads only the matching partitions and skips the rest of the table.[^bq-partitioned-tables]\n\n### 3.6 Identity\n\nEvery service runs as its own service account and holds only the roles it needs. The ingest API can publish to one topic. The loader can append to one dataset and connect to one database. No service account keys are created:\n\n- Cloud Run services use the service identity attached to the service.\n- Pods on GKE use Workload Identity Federation for GKE.\n- The loader signs in to PostgreSQL with IAM database authentication.\n- The deployment pipeline exchanges its own OIDC token for short-lived Google Cloud credentials through Workload Identity Federation.[^iam-wif]\n\n### 3.7 Rollout\n\nEach Cloud Run deployment creates a new revision that receives no traffic at first. Traffic then moves in four steps (5, 25, 50, and 100 percent) with a 15-minute hold at each step. If the error rate or the 95th percentile latency of the new revision breaches its objective during a hold, all traffic returns to the previous revision.[^run-rollouts]\n\n### 3.8 Observability\n\nAll three services are instrumented with OpenTelemetry and export spans to Cloud Trace. The ingest API starts a trace for every request and copies the W3C trace context into the Pub/Sub message attributes. The loader and the sessionizer continue that trace when they process the message, so a single trace shows the HTTP request, the publish, the delivery, and the warehouse write.\n\n## 4. Runtime Decision\n\n| Component | Runtime | Deciding factors |\n| :--- | :--- | :--- |\n| Ingest API | Cloud Run | Stateless, request-driven, bursty, benefits from scaling to zero |\n| Loader | Cloud Run | Stateless, one push request per message, scales with delivery rate |\n| Sessionizer | GKE Autopilot | In-memory state, streaming pull, backlog-based autoscaling |\n\nThe rule the team adopted: start on Cloud Run, and move a component to GKE Autopilot only when it needs something Cloud Run does not offer for that workload shape.\n\n## 5. Risks and Open Questions\n\n1. **Connection pressure on PostgreSQL.** A burst can add many loader instances at once, and each one holds database connections. The loader caps its maximum instance count and uses a small connection pool per instance.\n2. **Hot ordering keys.** Publish throughput per ordering key is limited, so one runaway session could lag behind. Session IDs should spread load evenly, but this needs a load test.\n3. **Exactly-once delivery.** Pub/Sub offers exactly-once delivery on pull subscriptions. The team will evaluate whether enabling it for the sessionizer removes the need for application-level deduplication there.\n4. **BigQuery subscription.** A subscription that writes straight to a BigQuery table could replace the loader for the raw table. It was set aside for now because the loader also validates and reshapes payloads.\n5. **Cloud Run worker pools.** Cloud Run also has a worker pool resource type for pull-based background work.[^run-overview] It was not evaluated for this brief. If it meets the sessionizer's state and scaling needs, the runtime decision in section 4 should be revisited.",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -78.42,
+       "y": -373.23,
+       "z": -131.73
+     },
+     {
+       "id": "wiki/index.md",
+       "label": "Wiki Index",
+       "baseName": "index",
+       "group": "anchor",
+       "color": "#EA4335",
+       "badge": "Anchor",
+       "type": "anchor",
+       "status": "stable",
+       "updated": "",
+       "tags": [],
+       "aliases": [],
+       "inDegree": 6,
+       "outDegree": 6,
+       "degree": 12,
+       "pagerank": 0.0852,
+       "isOrphan": false,
+       "excerpt": "Compiled knowledge directory for this OKF v0.3 bundle (see Master Index). Core Concepts: 7 notes in . Entities: 5 notes in . Architectural Patterns: 4 notes in . Source Summaries: 2 notes in . Synthesis: 3 notes in .",
+       "markdown": "# Wiki Index\n\nCompiled knowledge directory for this OKF v0.3 bundle (see [Master Index](../index.md)).\n\n## Sections\n\n- [Core Concepts](concepts/index.md): 7 notes in `wiki/concepts/`.\n- [Entities](entities/index.md): 5 notes in `wiki/entities/`.\n- [Architectural Patterns](patterns/index.md): 4 notes in `wiki/patterns/`.\n- [Source Summaries](sources/index.md): 2 notes in `wiki/sources/`.\n- [Synthesis](synthesis/index.md): 3 notes in `wiki/synthesis/`.\n",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 131.54,
+       "y": -39.6,
+       "z": -46.6
+     },
+     {
+       "id": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "label": "Idempotent Event Consumer and Dead-Letter Queue",
+       "baseName": "Idempotent Event Consumer and Dead-Letter Queue",
+       "group": "pattern",
+       "color": "#FBBC04",
+       "badge": "Pattern",
+       "type": "pattern",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/messaging",
+         "pattern/reliability",
+         "architecture/event-driven"
+       ],
+       "aliases": [],
+       "inDegree": 14,
+       "outDegree": 10,
+       "degree": 24,
+       "pagerank": 0.6821,
+       "isOrphan": false,
+       "excerpt": "An idempotent consumer records a deduplication key together with the effect of a message, so a redelivered message changes nothing. A dead letter topic takes messages that keep failing out of the main subscription, so one bad payload cannot stall the backlog. ...",
+       "markdown": "# Idempotent Event Consumer and Dead-Letter Queue\n\nAn **idempotent consumer** records a deduplication key together with the effect of a message, so a redelivered message changes nothing. A **dead-letter topic** takes messages that keep failing out of the main subscription, so one bad payload cannot stall the backlog. Together they make at-least-once delivery from [Pub/Sub](../entities/Cloud%20PubSub.md) safe to land in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](../entities/BigQuery.md).\n\n## Problem\n\n- **Redelivery is normal**: Pub/Sub offers at-least-once delivery by default. A message is redelivered when it is not acknowledged before its deadline, and in rare cases even after an acknowledgment succeeded.[^pubsub-subscriptions]\n- **Exactly-once delivery has a narrow scope**: It is available only on pull subscriptions and only within a single region. Push and export subscriptions do not support it, and a publisher that retries can still create several messages with different message IDs for one logical event.[^pubsub-exactly-once]\n- **Poison messages block healthy ones**: A message that can never be processed is retried until it expires, which consumes consumer capacity and hides the real backlog.[^pubsub-dead-letter]\n\n## Solution\n\n`​``mermaid\nflowchart TD\n  Topic[Events topic] --> Sub[Subscription with retry policy]\n  Sub --> Consumer[Idempotent consumer]\n  Sub -.->|Delivery attempts exhausted| DLT[Dead-letter topic]\n  Consumer --> Check{Event ID already recorded?}\n  Check -->|No| Write[Apply effect and record event ID]\n  Check -->|Yes| Skip[Skip the effect]\n  Write --> Ack[Acknowledge]\n  Skip --> Ack\n  DLT --> Triage[Triage subscription and replay tool]\n`​``\n\nThree rules hold the pattern together:\n\n- **Key on the event, not the delivery**: The producer assigns an `event_id` once, before the first publish attempt, and sends it with the message. The Pub/Sub message ID is not a safe key, because publisher retries can produce more than one ID for the same event.[^pubsub-exactly-once]\n- **Make it durable, then acknowledge**: The consumer acknowledges only after both the effect and the key are stored. A crash before the acknowledgment causes a redelivery, which the key check absorbs.\n- **Bound the retries**: The subscription uses exponential backoff and forwards a message to a dead-letter topic after a fixed number of delivery attempts.[^pubsub-retry-policy][^pubsub-dead-letter]\n\n## Sink Recipes\n\n| Sink | Deduplication mechanism | Remaining gap |\n| :--- | :--- | :--- |\n| [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), effect and key in one database | A unique constraint on `event_id`, written in the same transaction as the business change with `INSERT ... ON CONFLICT DO NOTHING` | None. The transaction commits both or neither. |\n| [BigQuery](../entities/BigQuery.md) append guarded by a [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) ledger | Look up `event_id` in the ledger, append the row, insert the key, then acknowledge | A crash between the append and the insert can leave a duplicate row, which readers remove by `event_id`. |\n| [BigQuery](../entities/BigQuery.md) through a committed Storage Write API stream | Row offsets give exactly-once appends within the stream. The default stream is at-least-once.[^bq-storage-write-api] | A replay through a different stream is not detected, so `event_id` stays in the table. |\n| [BigQuery](../entities/BigQuery.md) through a BigQuery subscription | Pub/Sub writes rows without consumer code and without exactly-once delivery, so readers deduplicate on `event_id`.[^pubsub-exactly-once] | A row that cannot be written is negatively acknowledged and can be forwarded to a dead-letter topic with an error attribute.[^pubsub-bigquery-subscriptions] |\n\nThe second row is the loader design in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md): a `processed_events` ledger with a primary key on `event_id`, and a deduplicating view for readers that need exact counts.\n\nWhen the effect and the key live in the same [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) database, one transaction covers both:\n\n`​``sql\nBEGIN;\n\nINSERT INTO processed_events (event_id, received_at)\nVALUES (:event_id, now())\nON CONFLICT (event_id) DO NOTHING;\n\n-- Run the business change only when the insert above affected one row.\nUPDATE tenant_usage\nSET event_count = event_count + 1\nWHERE tenant_id = :tenant_id;\n\nCOMMIT;\n`​``\n\nRead-time deduplication in [BigQuery](../entities/BigQuery.md) keeps one row per key. The partition filter comes before the window function, so the query still satisfies [Partition Filter Enforcement Guardrail](Partition%20Filter%20Enforcement%20Guardrail.md):\n\n`​``sql\nSELECT *\nFROM analytics.events\nWHERE event_ts >= TIMESTAMP_SUB(CURRENT_TIMESTAMP(), INTERVAL 1 DAY)\nQUALIFY ROW_NUMBER() OVER (PARTITION BY event_id ORDER BY event_ts) = 1;\n`​``\n\n## Dead-Letter Configuration\n\n- **Attach it to the subscription**: A dead-letter topic is a subscription property, with a maximum number of delivery attempts between 5 and 100.[^pubsub-dead-letter]\n- **Grant the forwarding roles**: The Pub/Sub service account needs permission to publish to the dead-letter topic and to acknowledge on the source subscription. Delivery attempts are counted only when these permissions are in place.[^pubsub-dead-letter]\n- **Give the dead-letter topic its own subscription**: A separate subscription receives the forwarded messages for analysis and replay.[^pubsub-dead-letter]\n- **Expect an approximate count**: Forwarding is best effort, so a message can arrive a few more times than the configured maximum. The idempotency key covers that gap.[^pubsub-dead-letter]\n- **Back off between attempts**: Subscriptions redeliver immediately by default. An exponential backoff policy, with delays between 0 and 600 seconds, gives a failing dependency time to recover.[^pubsub-retry-policy]\n- **Use the forwarding attributes**: Forwarded messages carry `CloudPubSubDeadLetterSourceSubscription` and `CloudPubSubDeadLetterSourceDeliveryCount`, which a replay tool can use to route messages back.[^pubsub-dead-letter]\n\nThe push subscription from the design brief, with five delivery attempts before forwarding:\n\n`​``bash\ngcloud pubsub subscriptions create loader-push \\\n  --topic=events-raw \\\n  --push-endpoint=LOADER_URL \\\n  --push-auth-service-account=PUSH_INVOKER_SERVICE_ACCOUNT \\\n  --ack-deadline=60 \\\n  --min-retry-delay=10s \\\n  --max-retry-delay=600s \\\n  --dead-letter-topic=events-dead-letter \\\n  --max-delivery-attempts=5\n`​``\n\n## Operational Signals\n\n- **Backlog age**: Alert on `subscription/oldest_unacked_message_age_by_region` to catch a consumer that is falling behind.[^pubsub-monitoring]\n- **Dead-letter volume**: Alert when `subscription/dead_letter_message_count` rises above zero.[^pubsub-monitoring]\n- **Duplicates absorbed**: Count skipped effects in the consumer. A sudden rise usually means the acknowledgment deadline is shorter than the processing time.\n- **Trace continuity**: Carry trace context in message attributes so a dead-lettered message can be tied back to the request that produced it, as described in [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Trade-offs\n\n- **Key storage grows**: Prune ledger rows once they are older than the longest window in which a message could still be redelivered or replayed.\n- **Ordering multiplies duplicates**: On a subscription with ordering keys, redelivering one message also redelivers every later message for that key, even acknowledged ones.[^pubsub-ordering] An ordered consumer needs the key check more, not less.\n- **External side effects are not covered**: An email or a call to another API is outside the stored effect. Pass `event_id` to the downstream service as its idempotency token.\n- **A ledger adds a dependency**: Every delivery now needs the database. Cap consumer instances and pool connections so a burst of deliveries does not exhaust [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).\n\n## Related Notes\n\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery modes this pattern builds on.\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) is the source of the loader, ledger, and dead-letter settings used as examples here.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) relies on idempotent handlers so work retried during a rollback is safe.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) turns this pattern into a launch gate.\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md) shows where the consumer sits in the end-to-end flow.",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 128.63,
+       "y": 88.16,
+       "z": -32.1
+     },
+     {
+       "id": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "label": "OpenTelemetry Trace Propagation Across Services",
+       "baseName": "OpenTelemetry Trace Propagation Across Services",
+       "group": "pattern",
+       "color": "#FBBC04",
+       "badge": "Pattern",
+       "type": "pattern",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/observability",
+         "pattern/distributed-tracing",
+         "opentelemetry/context-propagation"
+       ],
+       "aliases": [],
+       "inDegree": 13,
+       "outDegree": 9,
+       "degree": 22,
+       "pagerank": 0.5792,
+       "isOrphan": false,
+       "excerpt": "OpenTelemetry is a vendor neutral framework for generating and exporting traces, metrics, and logs.[^otel docs] This pattern uses it to carry one W3C context from the first HTTP request through Cloud Run, across Pub/Sub, and into Cloud SQL for PostgreSQL, so C...",
+       "markdown": "# OpenTelemetry Trace Propagation Across Services\n\nOpenTelemetry is a vendor-neutral framework for generating and exporting traces, metrics, and logs.[^otel-docs] This pattern uses it to carry one W3C `traceparent` context from the first HTTP request through [Cloud Run](../entities/Cloud%20Run.md), across [Pub/Sub](../entities/Cloud%20PubSub.md), and into [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), so Cloud Trace can show the whole path of an event as one trace.[^cloud-trace-docs]\n\n## Problem\n\n- **Each hop keeps its own telemetry**: Without a shared trace ID, latency and errors cannot be attributed across service boundaries.\n- **Asynchronous hops lose context**: HTTP instrumentation forwards headers automatically. A message broker and a database do not, unless the design carries the context for them.\n- **Partial traces mislead**: A trace that ends at the publish call suggests the request finished, while the consumer may still be retrying.\n\n## The Context\n\nThe `traceparent` header has four fields: a version, a 32-character trace ID, a 16-character parent span ID, and trace flags in which `01` means the parent sampled the span.[^cloud-trace-context]\n\n`​``text\ntraceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01\n`​``\n\nOpenTelemetry's default propagator reads and writes this header.[^otel-context-propagation] Google Cloud services that propagate trace context typically accept both `traceparent` and the older `X-Cloud-Trace-Context` header. New code should send `traceparent` and treat the older header as a fallback.[^cloud-trace-context]\n\n## Hop-by-Hop Design\n\n`​``mermaid\nsequenceDiagram\n  participant Client as Client\n  participant Run as Cloud Run API\n  participant Topic as Pub/Sub topic\n  participant Worker as Consumer\n  participant SQL as Cloud SQL\n  participant Trace as Cloud Trace\n  Client->>Run: HTTP request with traceparent\n  Run->>Topic: Publish with context attribute\n  Topic->>Worker: Deliver message\n  Note over Worker: Extract context, start process span\n  Worker->>SQL: Query with traceparent comment\n  Run-->>Trace: Export spans\n  Worker-->>Trace: Export spans\n  SQL-->>Trace: Send query plan trace\n`​``\n\n| Hop | Carrier | Design rule |\n| :--- | :--- | :--- |\n| Client to [Cloud Run](../entities/Cloud%20Run.md) | HTTP `traceparent` header | Server instrumentation extracts the context and starts a server span. Cloud Run also records its own request spans, sampled at no more than 0.1 requests per second for each instance.[^run-tracing] |\n| [Cloud Run](../entities/Cloud%20Run.md) to [Pub/Sub](../entities/Cloud%20PubSub.md) | Message attribute | The publisher injects the context into a message attribute. Pub/Sub client libraries do this when tracing is enabled, using an attribute with the `googclient_` prefix.[^pubsub-otel-tracing] |\n| [Pub/Sub](../entities/Cloud%20PubSub.md) to consumer | Message attribute | The consumer extracts the creation context and starts a process span that links to it.[^otel-messaging-spans] |\n| Consumer to [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Client span and SQL comment | Database instrumentation starts a client span. Sqlcommenter adds `traceparent` to the statement as a comment, and query insights can then show the query inside the application trace.[^sql-query-insights] |\n| Every hop to logs | Structured log fields | Each service writes the trace and span identifiers into its log entries so they are linked to the trace.[^trace-log-link] |\n\n## Parent or Link Across the Queue\n\nThe messaging conventions use span links as the default way to correlate producers and consumers. A span can have only one parent, so links are the only structure that also works for batches and for several consumers of one message. When a handler processes a single message, the process span may instead use the creation context as its parent, which gives one continuous trace.[^otel-messaging-spans]\n\n- **Single-message handlers**: Use the creation context as the parent. The trace reads top to bottom from the HTTP request to the database write.\n- **Batch consumers**: Start one span for the batch and add a link for each message.\n- **Redeliveries**: Each delivery attempt starts a new process span tied to the same creation context. Retries and dead-lettering in [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) then appear as repeated spans instead of disappearing.\n\n## Sampling\n\n- **Decide once, at the edge**: Head sampling makes the decision as early as possible, without inspecting the whole trace.[^otel-sampling] Downstream services should follow the sampled flag they receive, so a trace is either complete or absent.\n- **Do not rely on platform spans alone**: Because Cloud Run limits the rate of the request spans it records, application-side sampling is what determines coverage for high-volume services.[^run-tracing]\n- **Keep errors visible**: Head sampling cannot guarantee that every failing trace is kept. Use tail sampling in a collector where that matters.[^otel-sampling]\n\n## Implementation Notes\n\n- **One propagator everywhere**: Configure W3C trace context in every service. Mixed propagators break the chain at the first boundary.\n- **Keyless export**: Exporters authenticate with the identity attached to the workload, which needs the Cloud Trace agent role.[^pubsub-otel-tracing] No key file is involved, in line with [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Name the revision**: Add the service name and the Cloud Run revision as resource attributes so canary traffic can be compared in [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Keep payloads out**: Put identifiers in span attributes, never message bodies, credentials, or personal data.\n- **Test the chain**: Send one synthetic request and confirm that a single trace contains the server span, the publish span, the process span, and the database client span.\n\n## Trade-offs\n\n- **Instrumentation coverage varies**: Sqlcommenter supports specific frameworks and drivers. Statements issued outside them carry no trace comment.[^sql-query-insights]\n- **Long gaps stretch traces**: A message that waits in a backlog makes a parent-child trace very long. Links keep producer and consumer traces separate and still navigable.\n- **Older services need an update**: A service that only understands `X-Cloud-Trace-Context` should be changed to prefer `traceparent`.[^cloud-trace-context]\n\n## Related Notes\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) sets the goal this pattern meets: one trace from the client request to the warehouse write.\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery paths that carry the context.\n- [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) uses the trace to explain retries.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) uses per-revision traces as rollout evidence.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) requires one end-to-end trace before launch.",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 302.66,
+       "y": 178.12,
+       "z": 75.33
+     },
+     {
+       "id": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "label": "Partition Filter Enforcement Guardrail",
+       "baseName": "Partition Filter Enforcement Guardrail",
+       "group": "pattern",
+       "color": "#FBBC04",
+       "badge": "Pattern",
+       "type": "pattern",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/data",
+         "pattern/governance",
+         "bigquery/partitioning"
+       ],
+       "aliases": [],
+       "inDegree": 10,
+       "outDegree": 6,
+       "degree": 16,
+       "pagerank": 0.5322,
+       "isOrphan": false,
+       "excerpt": "Setting on a partitioned BigQuery table makes the engine reject any query that has no usable filter on the partitioning column. The guardrail turns a team convention (\"always filter by date\") into a rule that is enforced at query time. Partitioning helps only ...",
+       "markdown": "# Partition Filter Enforcement Guardrail\n\nSetting `require_partition_filter` on a partitioned [BigQuery](../entities/BigQuery.md) table makes the engine reject any query that has no usable filter on the partitioning column. The guardrail turns a team convention (\"always filter by date\") into a rule that is enforced at query time.\n\n## Problem\n\n- **Partitioning helps only when queries use it**: A query without a predicate on the partitioning column reads every partition, however well the table is laid out.\n- **Regressions are silent**: A dashboard, a scheduled query, or an ad hoc exploration can drop the date filter and still return correct results, only slower and over far more data.\n- **Review does not scale**: Code review catches some unfiltered queries in pipelines. It never sees queries typed into a console or generated by a tool.\n\n## Solution\n\nEnable the option when the table is created:[^bq-create-partitioned]\n\n`​``sql\nCREATE TABLE analytics.events\n(\n  event_id   STRING    NOT NULL,\n  event_ts   TIMESTAMP NOT NULL,\n  tenant_id  STRING    NOT NULL,\n  event_type STRING    NOT NULL,\n  session_id STRING,\n  payload    JSON\n)\nPARTITION BY DATE(event_ts)\nCLUSTER BY tenant_id, event_type\nOPTIONS (\n  require_partition_filter = TRUE,\n  partition_expiration_days = 400\n);\n`​``\n\nOr add it to an existing partitioned table:[^bq-manage-partitioned]\n\n`​``sql\nALTER TABLE analytics.events\nSET OPTIONS (require_partition_filter = TRUE);\n`​``\n\nAfter that, a query with no qualifying predicate fails with an error stating that the table cannot be queried without a filter that can be used for partition elimination. The requirement also applies to views and materialized views that reference the table.[^bq-query-partitioned]\n\n## What Counts as a Filter\n\nEvery query must include at least one predicate that references only the partitioning column.[^bq-manage-partitioned] For ingestion-time partitioned tables, the predicate uses the `_PARTITIONTIME` or `_PARTITIONDATE` pseudocolumn.[^bq-query-partitioned]\n\n| Predicate on `analytics.events` | Outcome |\n| :--- | :--- |\n| `WHERE event_ts >= TIMESTAMP('[..]')` | Accepted. Only matching partitions are read. |\n| `WHERE event_ts >= TIMESTAMP('[..]') AND tenant_id = 'tenant-042'` | Accepted. Clustering narrows the read further. |\n| `WHERE tenant_id = 'tenant-042'` | Rejected. No predicate on the partitioning column. |\n| `WHERE event_ts >= TIMESTAMP('[..]') OR tenant_id = 'tenant-042'` | Rejected. The predicate does not reference only the partitioning column. |\n\n## Why It Contradicts the Legacy Layout\n\n[Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) treats a full table scan as the normal access path: there is no partitioning column, so every reader scans the whole history. This guardrail takes the opposite position and makes an unfiltered scan an error. The two cannot be applied to the same table, which is why the relationship is recorded as a contradiction rather than a refinement.\n\nMoving from one to the other is a migration, not a setting. [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records the route taken for the legacy table in this vault:\n\n- **Rebuild the table as partitioned and clustered**, with the option set, following [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md).\n- **Backfill history** into the new table and point writers at it.\n- **Repoint readers through a compatibility view**. Because the requirement also applies to views, each query through the view now has to carry a date filter.\n- **Retire the legacy table** once the row counts of the two tables match.\n\n## Rollout on Existing Tables\n\n- **Inventory**: List base tables that do not yet have the option, using the `TABLE_OPTIONS` view.[^bq-table-options]\n- **Observe**: Find the queries that would start failing, using the job history that [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) already reads.\n- **Enforce**: Apply the `ALTER TABLE` statement table by table, starting with the largest.\n- **Retain**: Add `partition_expiration_days` so old partitions are removed automatically.[^bq-manage-partitioned]\n\n`​``sql\nSELECT\n  t.table_schema,\n  t.table_name\nFROM\n  analytics.INFORMATION_SCHEMA.TABLES AS t\nLEFT JOIN\n  analytics.INFORMATION_SCHEMA.TABLE_OPTIONS AS o\n  ON o.table_schema = t.table_schema\n  AND o.table_name = t.table_name\n  AND o.option_name = 'require_partition_filter'\nWHERE\n  t.table_type = 'BASE TABLE'\n  AND COALESCE(o.option_value, 'false') != 'true'\nORDER BY\n  t.table_name;\n`​``\n\n## Trade-offs\n\n- **A filter is required, a narrow filter is not**: `WHERE event_ts > TIMESTAMP('1970-01-01')` satisfies the rule and still reads everything. Pair the guardrail with [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) to see how much each query actually scans. The governance notes add a second limit for the same reason: scheduled queries and dashboard connections set a maximum bytes billed value, so an over-wide query fails instead of running.\n- **Existing queries break at once**: Turning the option on fails every unfiltered reader immediately. Stage the change and announce it.\n- **Small or short-lived tables may not need it**: Reference tables that are read in full by design can leave the option off. Whether a short-lived sandbox dataset needs the rule is an open item in the governance notes.\n- **Full-history jobs stay possible**: A backfill or training job can pass an explicit wide range. The intent is then visible in the SQL instead of implied by omission.\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) defines the layout this guardrail protects.\n- [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures whether queries prune in practice.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records the rule that every partitioned table in the `analytics` dataset sets this option.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) lists the guardrail as a launch gate.",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 332.62,
+       "y": 201.73,
+       "z": 81.16
+     },
+     {
+       "id": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "label": "Revision Traffic Splitting and Canary Rollback",
+       "baseName": "Revision Traffic Splitting and Canary Rollback",
+       "group": "pattern",
+       "color": "#FBBC04",
+       "badge": "Pattern",
+       "type": "pattern",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/compute",
+         "pattern/release-engineering",
+         "architecture/serverless"
+       ],
+       "aliases": [],
+       "inDegree": 10,
+       "outDegree": 9,
+       "degree": 19,
+       "pagerank": 0.4245,
+       "isOrphan": false,
+       "excerpt": "Every deployment to Cloud Run creates a new revision. This pattern releases that revision with no traffic, shifts a small share of requests to it, and moves forward only while health signals stay inside the service level objective. Rolling back is a routing ch...",
+       "markdown": "# Revision Traffic Splitting and Canary Rollback\n\nEvery deployment to [Cloud Run](../entities/Cloud%20Run.md) creates a new revision. This pattern releases that revision with no traffic, shifts a small share of requests to it, and moves forward only while health signals stay inside the service-level objective. Rolling back is a routing change, not a rebuild.\n\n## Problem\n\n- **All-at-once releases expose every user**: A regression that reaches 100 percent of traffic immediately becomes an incident.\n- **Probes prove readiness, not correctness**: Startup, liveness, and readiness probes tell Cloud Run when an instance can start, must restart, or should receive traffic.[^run-health-checks] They do not show whether the new code returns more errors or responds more slowly under real requests.\n- **Slow rollbacks extend incidents**: A rollback that needs a new build and deploy takes minutes that a routing change does not.\n\n## Solution\n\n`​``mermaid\nflowchart TD\n  Deploy[Deploy revision with no traffic] --> Smoke{Smoke test on tag URL passes?}\n  Smoke -->|No| Stop[Stop and fix forward]\n  Smoke -->|Yes| Canary[Shift 5 percent to canary]\n  Canary --> Gate{Error ratio and latency within SLO?}\n  Gate -->|Yes| Promote[Step to 25, 50, then 100 percent]\n  Gate -->|No| Rollback[Route 100 percent to stable revision]\n`​``\n\n- **Deploy dark**: Deploy with `--no-traffic` and a tag. The tag gives the revision its own URL, so it can be tested directly without serving production requests.[^run-rollouts]\n- **Shift a small share**: Assign a low percentage, for example 5 percent, to the tagged revision. Changing the split does not require a redeploy.[^run-rollouts]\n- **Hold at the gate**: Keep the split for a fixed observation window and compare the canary with the stable revision. The rollout in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) holds each step for 15 minutes and watches the error rate and the 95th percentile latency of the new revision.\n- **Promote in steps**: Repeat the gate at each increment until the canary serves all traffic.\n- **Roll back by routing**: Send 100 percent of traffic to the previous revision by name. Requests already in flight are not dropped during the change.[^run-rollouts]\n\n`​``bash\n# 1. Deploy the candidate without traffic and tag it for smoke tests.\ngcloud run deploy events-ingest --image IMAGE_URL --no-traffic --tag canary\n\n# 2. Send 5 percent of requests to the tagged revision.\ngcloud run services update-traffic events-ingest --to-tags canary=5\n\n# 3a. Promote after the gate passes.\ngcloud run services update-traffic events-ingest --to-tags canary=100\n\n# 3b. Or roll back to the last known good revision.\ngcloud run services update-traffic events-ingest --to-revisions STABLE_REVISION=100\n`​``\n\n## Health Gate\n\n| Signal | Where it comes from | Example rollback trigger |\n| :--- | :--- | :--- |\n| Instance readiness | Startup and readiness probes on the revision[^run-health-checks] | The revision never becomes ready, or instances keep leaving rotation |\n| Server error ratio | Request count for the `cloud_run_revision` resource, compared per revision[^run-monitoring] | The canary error ratio exceeds the stable revision by an agreed margin |\n| Latency | Request latencies for the same resource[^run-monitoring] | The canary 95th percentile crosses the objective |\n| Error budget | The service-level objective and its error budget in service monitoring[^slo-monitoring] | The budget is consumed faster than the agreed rate during the rollout |\n| Downstream pressure | Connection counts on [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) and backlog age on [Pub/Sub](../entities/Cloud%20PubSub.md) | Either grows only after the traffic shift |\n\nThe margins and window lengths are team decisions derived from the service's own objective. They are not platform defaults.\n\n## Automating the Gate\n\nCloud Deploy can run the same sequence as a pipeline. Its canary strategy creates one phase per percentage increment plus a final stable phase, lets Cloud Run split traffic between the old and new revisions, and can run a verify job in each phase.[^deploy-canary] Keep the manual commands above documented as the break-glass path.\n\n## Preconditions and Trade-offs\n\n- **Schema changes must be backward compatible**: Both revisions run at the same time against the same [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) database. Add columns first, switch readers and writers, and remove old columns in a later release.\n- **Handlers must be idempotent**: A request or event retried during a rollback may be handled by either revision. [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) makes that safe.\n- **The split is per request**: One user can reach both revisions during a rollout, so responses must stay compatible. Session affinity changes how the split behaves and should be tested on purpose.[^run-rollouts]\n- **Low traffic weakens the signal**: A 5 percent share of a few requests per minute says little. Lengthen the window or drive synthetic requests at the tag URL.\n- **Traces need the revision name**: Record the `K_REVISION` environment variable as a resource attribute so canary spans can be filtered, as described in [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Related Notes\n\n- [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) explains revisions and request-driven scaling.\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) is the source of the four-step rollout used as the example here.\n- [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) compares this rollout model with Kubernetes rolling updates.\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md) requires a tested rollback before launch.",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 108.68,
+       "y": 271.1,
+       "z": 4.6
+     },
+     {
+       "id": "wiki/patterns/index.md",
+       "label": "Architectural Patterns",
+       "baseName": "index",
+       "group": "anchor",
+       "color": "#EA4335",
+       "badge": "Anchor",
+       "type": "anchor",
+       "status": "stable",
+       "updated": "",
+       "tags": [],
+       "aliases": [],
+       "inDegree": 1,
+       "outDegree": 6,
+       "degree": 7,
+       "pagerank": 0.0188,
+       "isOrphan": false,
+       "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). Idempotent Event Consumer and Dead Letter Queue: Pair a deduplication key with a dead letter topic so at least once Pub/Sub delivery produces exactly one durable effect in Cloud SQL for Postgre...",
+       "markdown": "# Architectural Patterns\n\nOKF v0.3 subdirectory index for `wiki/patterns/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [Idempotent Event Consumer and Dead-Letter Queue](Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md): Pair a deduplication key with a dead-letter topic so at-least-once Pub/Sub delivery produces exactly one durable effect in Cloud SQL for PostgreSQL or BigQuery.\n- [OpenTelemetry Trace Propagation Across Services](OpenTelemetry%20Trace%20Propagation%20Across%20Services.md): Carry one W3C traceparent context from the first HTTP request through Cloud Run, across Pub/Sub, and into Cloud SQL for PostgreSQL so a single trace shows the whole path of an event.\n- [Partition Filter Enforcement Guardrail](Partition%20Filter%20Enforcement%20Guardrail.md): Set require_partition_filter on large partitioned BigQuery tables so the engine rejects any query that cannot prune partitions.\n- [Revision Traffic Splitting and Canary Rollback](Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md): Release each Cloud Run revision with no traffic, shift requests to it in small steps, and return to the last good revision when health signals leave the service-level objective.\n",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 69.77,
+       "y": 94.21,
+       "z": -101.99
+     },
+     {
+       "id": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "label": "Cloud Run vs GKE Autopilot Decision Matrix",
+       "baseName": "Cloud Run vs GKE Autopilot Decision Matrix",
+       "group": "synthesis",
+       "color": "#00ACC1",
+       "badge": "Synthesis",
+       "type": "synthesis",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/compute",
+         "synthesis/decision-matrix",
+         "architecture/containers"
+       ],
+       "aliases": [],
+       "inDegree": 11,
+       "outDegree": 15,
+       "degree": 26,
+       "pagerank": 0.419,
+       "isOrphan": false,
+       "excerpt": "Cloud Run and Google Kubernetes Engine in Autopilot mode both run the same container image without node management by the team. The decision is how much of the Kubernetes API the workload needs. Cloud Run is best suited to stateless, request driven and event d...",
+       "markdown": "# Cloud Run vs GKE Autopilot Decision Matrix\n\n[Cloud Run](../entities/Cloud%20Run.md) and [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) in Autopilot mode both run the same container image without node management by the team. The decision is how much of the Kubernetes API the workload needs. Cloud Run is best suited to stateless, request-driven and event-driven services, while GKE is best suited to stateful applications, complex microservices, and cases where deep control over Kubernetes is essential.[^gke-and-cloud-run]\n\n## Decision Table\n\n| Criterion | Lean toward [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) | Lean toward [Autopilot](../concepts/GKE%20Autopilot.md) | Related note |\n| :--- | :--- | :--- | :--- |\n| Infrastructure to operate | No cluster to create or manage[^run-overview] | Google manages nodes, while the team stays responsible for the core Kubernetes aspects[^gke-autopilot-overview][^gke-and-cloud-run] | [Autopilot concept](../concepts/GKE%20Autopilot.md) |\n| Workload shape | Stateless services, functions, and jobs that run to completion[^gke-and-cloud-run] | Stateful applications and complex microservices with specific resource needs[^gke-and-cloud-run] | [Reference architecture](Google%20Cloud%20Serverless%20Analytics%20Reference.md) |\n| Kubernetes API | Not needed by the workload | Operators, custom resources, or existing manifests are part of the design | [GKE](../entities/Google%20Kubernetes%20Engine.md) |\n| Scaling | Request-driven, down to zero instances when idle[^run-autoscaling] | Replica counts follow CPU, memory, or custom metrics | [Serverless containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) |\n| Request shape | HTTP, gRPC, or WebSocket requests that finish within the timeout, 5 minutes by default and 60 at most[^run-overview][^run-request-timeout] | Custom TCP or UDP protocols, or work that outlives a request timeout | [Cloud Run](../entities/Cloud%20Run.md) |\n| Event consumption | Push delivery to a service, or a worker pool for always-on pull consumers[^run-overview] | Consumers that also need Kubernetes scheduling, storage, or operators | [Pub/Sub pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) |\n| State | State is kept in [Cloud SQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](../entities/BigQuery.md) | Pods need stable identities or a persistent volume for each replica | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| Rollouts | Built-in revision traffic splitting[^run-rollouts] | Rolling updates, with canaries added through a gateway or delivery pipeline | [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Identity | A service account attached to each service[^run-service-identity] | Kubernetes ServiceAccounts referenced directly in IAM policies[^gke-workload-identity] | [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| Tracing | Not a differentiator: OpenTelemetry spans are exported the same way | Not a differentiator: OpenTelemetry spans are exported the same way | [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n\n## Illustrative Workload Mix\n\nThe chart below is a planning example for a platform team that sorts its container workloads by class. The percentages are illustrative, not measured data. Replace them with your own inventory before using the chart in a review.\n\n`​``mermaid\npie title Illustrative workload mix by class\n  \"Stateless HTTP APIs\" : 40\n  \"Event-driven consumers\" : 20\n  \"Scheduled and batch jobs\" : 15\n  \"Stateful services\" : 15\n  \"Operators and custom agents\" : 10\n`​``\n\n| Workload class | Usual home | Reason |\n| :--- | :--- | :--- |\n| Stateless HTTP APIs | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) service | Request-driven scaling and revision traffic splitting cover the need |\n| Event-driven consumers | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) service or worker pool | Push and pull consumers of [Pub/Sub](../entities/Cloud%20PubSub.md) run without a cluster |\n| Scheduled and batch jobs | [Cloud Run](../concepts/Cloud%20Run%20Serverless%20Containers.md) job | The task runs to completion and then releases its instances |\n| Stateful services | [Autopilot](../concepts/GKE%20Autopilot.md) | Stable pod identity and persistent volumes are Kubernetes features |\n| Operators and custom agents | [Autopilot](../concepts/GKE%20Autopilot.md) | Custom resources and controllers require the Kubernetes API |\n\nIn this example, the first three classes, 75 percent of workloads, lean toward Cloud Run and the remaining 25 percent lean toward Autopilot.\n\n## Applied to the Design Brief\n\n[Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) places three components with the same criteria:\n\n| Component | Runtime | Deciding factors |\n| :--- | :--- | :--- |\n| Ingest API | [Cloud Run](../entities/Cloud%20Run.md) | Stateless, request-driven, and bursty, with scaling to zero overnight |\n| Loader | [Cloud Run](../entities/Cloud%20Run.md) | Stateless, one push request for each message from [Pub/Sub](../entities/Cloud%20PubSub.md) |\n| Sessionizer | [GKE](../entities/Google%20Kubernetes%20Engine.md) in [Autopilot](../concepts/GKE%20Autopilot.md) mode | In-memory session state, a long-lived streaming pull connection, and scaling on backlog |\n\nThe brief leaves one question open: Cloud Run worker pools, which handle always-on pull workloads, were not evaluated for the sessionizer.[^run-overview] If they meet its state and scaling needs, that placement should be revisited.\n\n## Decision Rules\n\n- **Start with the simpler runtime**: Place a new stateless workload on Cloud Run and move it only when it needs something Cloud Run does not offer for that workload shape. The same image runs on both platforms, and the Cloud Run Admin API v1 is designed to be compatible with the Kubernetes API, which keeps a later move small.[^gke-and-cloud-run]\n- **Treat Kubernetes features as hard requirements**: Custom resources, operators, per-replica persistent volumes, and non-HTTP protocols point to Autopilot regardless of team preference.\n- **Use both when the system has both shapes**: Running some workloads on each platform is a supported strategy.[^gke-and-cloud-run] [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md) does exactly that, with ingestion on Cloud Run and stateful processing on Autopilot.\n- **Keep the cross-cutting controls identical**: Identity, tracing, and idempotent event handling should not depend on the runtime. [Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md) applies to both.\n- **Revisit when the shape changes**: A Cloud Run service that has grown always-on instances and several sidecars, or a Deployment that is one stateless container scaled by request load, is a sign the workload sits on the wrong side of the table.\n\n## Related Notes\n\n- [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) and [GKE Autopilot](../concepts/GKE%20Autopilot.md) describe each runtime on its own terms.\n- [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) details the Cloud Run rollout model referenced in the table.\n- [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) covers keyless identity for both runtimes.",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -339.79,
+       "y": 147.0,
+       "z": -170.33
+     },
+     {
+       "id": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "label": "Google Cloud Serverless Analytics Reference",
+       "baseName": "Google Cloud Serverless Analytics Reference",
+       "group": "synthesis",
+       "color": "#00ACC1",
+       "badge": "Synthesis",
+       "type": "synthesis",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/architecture",
+         "synthesis/serverless",
+         "architecture/event-driven"
+       ],
+       "aliases": [],
+       "inDegree": 18,
+       "outDegree": 20,
+       "degree": 38,
+       "pagerank": 0.8878,
+       "isOrphan": false,
+       "excerpt": "This synthesis connects stateless ingestion on Cloud Run, asynchronous delivery through Pub/Sub, stateful processing on Google Kubernetes Engine, a deduplication ledger in Cloud SQL for PostgreSQL, and partitioned analytics in BigQuery into one composable refe...",
+       "markdown": "# Google Cloud Serverless Analytics Reference\n\nThis synthesis connects stateless ingestion on [Cloud Run](../entities/Cloud%20Run.md), asynchronous delivery through [Pub/Sub](../entities/Cloud%20PubSub.md), stateful processing on [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md), a deduplication ledger in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), and partitioned analytics in [BigQuery](../entities/BigQuery.md) into one composable reference pattern.[^gcp-arch-center] It generalizes the platform described in [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) and the table rules in [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md).\n\n## End-to-End Sequence\n\n`​``mermaid\nsequenceDiagram\n  autonumber\n  participant Client as Client\n  participant Ingest as Cloud Run ingest API\n  participant Topic as Pub/Sub topic\n  participant Loader as Cloud Run loader\n  participant SQL as Cloud SQL ledger\n  participant BQ as BigQuery\n  participant GKE as GKE sessionizer\n  Client->>Ingest: POST /events with traceparent\n  Ingest->>Topic: Publish with event_id\n  Ingest-->>Client: Success after publish is acknowledged\n  Topic->>Loader: Push delivery\n  Loader->>SQL: Look up event_id\n  Loader->>BQ: Append row to analytics.events\n  Loader->>SQL: Insert event_id\n  Loader-->>Topic: Success response acknowledges\n  Topic->>GKE: Streaming pull with ordering keys\n  GKE->>BQ: Write closed sessions\n  Note over Topic,Loader: Five failed deliveries go to a dead-letter topic\n`​``\n\n## Component Roles\n\n| Layer | Service | Role in the flow | Governing notes |\n| :--- | :--- | :--- | :--- |\n| Ingestion edge | [Cloud Run](../entities/Cloud%20Run.md) | Validates each event, publishes it, and reports success only after the publish is acknowledged | [Serverless containers](../concepts/Cloud%20Run%20Serverless%20Containers.md), [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Event backbone | [Pub/Sub](../entities/Cloud%20PubSub.md) | Buffers events and delivers them at least once to a push and a pull subscription[^pubsub-subscriptions] | [Pub/Sub pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md), [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| Stateless loading | [Cloud Run](../entities/Cloud%20Run.md) | Turns each pushed message into one appended row | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n| Stateful processing | [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) | Holds open sessions in memory and scales on backlog, on Autopilot | [GKE Autopilot](../concepts/GKE%20Autopilot.md), [Decision matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) |\n| Deduplication ledger | [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Records each processed `event_id` under a primary key | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| Analytics | [BigQuery](../entities/BigQuery.md) | Stores events in a table partitioned by day and clustered by tenant and event type[^bq-partitioned-tables] | [Partitioning and clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [Filter guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) |\n\n## Design Decisions\n\n- **Success means published**: The ingestion service validates, publishes, and only then answers the client. Slow or failing downstream work never holds a client connection open, and an accepted event no longer depends on the ingest instance.\n- **One topic, two delivery modes**: A push subscription drives the stateless loader, and a pull subscription with ordering keys feeds the stateful consumer. [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) explains the choice.\n- **Each workload on the runtime that fits it**: Stateless, request-driven services suit Cloud Run. Stateful applications and workloads that need deep control over Kubernetes suit GKE.[^gke-and-cloud-run] [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) gives the criteria.\n- **Idempotency instead of exactly-once**: Delivery is at least once, so the loader follows [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) and the events table keeps `event_id` for read-time deduplication.\n- **No stored credentials**: Cloud Run services use their attached identity, GKE pods use Workload Identity Federation for GKE, and the loader signs in to PostgreSQL with IAM database authentication. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Partitioned by default**: Event tables follow [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), and [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) rejects queries that cannot prune. This replaces the layout recorded in [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md).\n- **One trace per event**: The `traceparent` context travels in message attributes from the HTTP request to the warehouse write, following [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Alternative Considered\n\nA BigQuery subscription can write messages straight to a table with no consumer code.[^pubsub-bigquery-subscriptions] The design brief set it aside because its loader also validates and reshapes payloads. It remains the simpler choice when messages can land unchanged.\n\n## Architectural Composition\n\n- **Stateless edge and ingestion**: Deploy bursty HTTP APIs and webhook receivers on [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md) so capacity follows demand, and release them with [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Asynchronous backbone**: Use the delivery modes in [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) to separate ingestion from processing and to absorb bursts.\n- **Stateful and operator-driven services**: Run long-lived Kubernetes workloads, custom controllers, and multi-container pods on [GKE Autopilot](../concepts/GKE%20Autopilot.md).\n- **Analytical storage layout**: Land telemetry in tables configured with [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) and validate scan efficiency with [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md).\n\n## Operating the Reference\n\n[Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md) turns the decisions above into launch gates: keyless identity, an end-to-end trace, a tested rollback, duplicate-safe consumers, and bounded analytical scans.\n\n## Source Context\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) supplies the components, targets, and runtime decisions.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) supplies the table layout, scan, and access rules.",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -64.47,
+       "y": 211.36,
+       "z": -180.5
+     },
+     {
+       "id": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "label": "Production Readiness and Observability Checklist",
+       "baseName": "Production Readiness and Observability Checklist",
+       "group": "synthesis",
+       "color": "#00ACC1",
+       "badge": "Synthesis",
+       "type": "synthesis",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/operations",
+         "synthesis/production-readiness",
+         "architecture/observability"
+       ],
+       "aliases": [],
+       "inDegree": 18,
+       "outDegree": 15,
+       "degree": 33,
+       "pagerank": 0.9449,
+       "isOrphan": false,
+       "excerpt": "This checklist is the launch gate for Google Cloud Serverless Analytics Reference. It unites five controls that are each defined in their own note, and asks for one piece of verifiable evidence per control. The selection follows the operational excellence and ...",
+       "markdown": "# Production Readiness and Observability Checklist\n\nThis checklist is the launch gate for [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md). It unites five controls that are each defined in their own note, and asks for one piece of verifiable evidence per control. The selection follows the operational excellence and reliability pillars of the Well-Architected Framework: define objectives, monitor comprehensively, manage change, and recover automatically.[^waf-operational-excellence][^waf-reliability]\n\n## Gate Order\n\n`​``mermaid\nflowchart LR\n  Identity[Keyless identity] --> Trace[End-to-end trace]\n  Trace --> Rollout[Safe rollout]\n  Rollout --> Consumer[Duplicate-safe consumers]\n  Consumer --> Scans[Bounded analytical scans]\n  Scans --> Launch([Production launch])\n`​``\n\nThe order is deliberate. Telemetry export and database access depend on identity, the rollout gate needs traces as evidence, and the consumer and scan gates are verified by replaying traffic through a release that can be rolled back.\n\n## Launch Gates\n\n| Gate | Control | Pass criteria | Evidence | Owning note |\n| :--- | :--- | :--- | :--- | :--- |\n| 1 | Keyless identity | No user-managed service account keys exist. Workloads use attached or federated identities, and database logins use IAM authentication.[^iam-wif][^sql-iam-auth] | Empty key inventory and reviewed IAM bindings | [Keyless identity](../concepts/Workload%20Identity%20Federation.md) |\n| 2 | End-to-end trace | One synthetic event produces a single trace in Cloud Trace that covers the HTTP request, the publish, the consumer, and the SQL statement.[^cloud-trace-docs] | Link to the trace | [Trace propagation](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) |\n| 3 | Safe rollout | New revisions start with no traffic and pass a canary gate with a fixed hold at each step, and the rollback command has been exercised. | Record of the last rollback drill | [Canary rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| 4 | Duplicate-safe consumers | Delivering the same event twice produces one durable effect. The dead-letter topic has a subscription and an alert.[^pubsub-monitoring] | Replay test result and alert policy | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n| 5 | Bounded analytical scans | Event tables require a partition filter, scheduled queries set a scan limit, and recent job history shows no unexpected full scans.[^bq-jobs-view] | Output of the attested computation | [Pruning check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) |\n\n## Signals to Alert On\n\n| Signal | Source | What it protects |\n| :--- | :--- | :--- |\n| Error budget consumption | Service-level objective on the [Cloud Run](../entities/Cloud%20Run.md) service[^slo-monitoring] | Stops a rollout before users notice |\n| Oldest unacknowledged message age | Regional backlog metric on the [Pub/Sub](../entities/Cloud%20PubSub.md) subscription[^pubsub-monitoring] | Shows a consumer that is falling behind |\n| Dead-letter message count | Forwarding metric on the same subscription[^pubsub-monitoring] | Surfaces poison messages |\n| Connection saturation | Database metrics for [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | Catches a consumer or canary that exhausts connections |\n| Bytes processed per query | Job history in [BigQuery](../entities/BigQuery.md)[^bq-jobs-view] | Detects pruning regressions on event tables |\n\n## What the Controls Share\n\n- **Identity comes first**: Trace exporters, publishers, and database clients all authenticate as the workload. When identity is misconfigured the first symptom is often missing telemetry, which looks like an observability fault. Closing [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) first removes that ambiguity.\n- **Idempotency makes rollback safe**: A rollback replays work that was in flight. Without the deduplication keys from [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md), [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) would trade one incident for another.\n- **Tracing is the evidence for the other gates**: The revision attribute shows which revision handled a request, repeated process spans show retries, and the SQL comment ties a slow statement to its request. [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md) is therefore a dependency of the rollout and consumer gates, not an optional extra.\n- **Prevention and measurement are different controls**: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) blocks unfiltered queries at query time, while [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures what queries actually scanned. The gate asks for both because a required filter can still be too wide.\n\n## Review Cadence\n\n- **Before the first launch**: Pass all five gates and record the evidence.\n- **Every release**: Run gates 2 and 3 in the delivery pipeline.\n- **Weekly**: Run [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) over the last 7 days of jobs, as the governance notes require, and review the dead-letter subscription.\n- **After an incident**: Add the signal that would have caught it, then update this note.\n\n## Source Context\n\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) states the targets behind gates 1 to 4: no exported keys, one trace for each event, a staged rollout, and duplicates removable by `event_id`.\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) states the rules behind gate 5 and leaves open whether the pruning check should block a deployment or only report.\n\n## Related Notes\n\n- [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md) is the architecture these gates protect.\n- [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) explains why the gates do not depend on the runtime.\n- [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) describes the delivery behavior behind gate 4.\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) is the preventive half of gate 5.",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -311.42,
+       "y": 75.08,
+       "z": -53.86
+     },
+     {
+       "id": "wiki/synthesis/index.md",
+       "label": "Synthesis",
+       "baseName": "index",
+       "group": "anchor",
+       "color": "#EA4335",
+       "badge": "Anchor",
+       "type": "anchor",
+       "status": "stable",
+       "updated": "",
+       "tags": [],
+       "aliases": [],
+       "inDegree": 1,
+       "outDegree": 5,
+       "degree": 6,
+       "pagerank": 0.0188,
+       "isOrphan": false,
+       "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). Cloud Run vs GKE Autopilot Decision Matrix: Criteria for placing a containerized workload on Cloud Run or GKE Autopilot, with a decision table and an illustrative workload mix. Google Cloud Ser...",
+       "markdown": "# Synthesis\n\nOKF v0.3 subdirectory index for `wiki/synthesis/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [Cloud Run vs GKE Autopilot Decision Matrix](Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md): Criteria for placing a containerized workload on Cloud Run or GKE Autopilot, with a decision table and an illustrative workload mix.\n- [Google Cloud Serverless Analytics Reference](Google%20Cloud%20Serverless%20Analytics%20Reference.md): Reference architecture combining Cloud Run ingestion and loading, Pub/Sub delivery, a stateful GKE Autopilot consumer, a Cloud SQL for PostgreSQL deduplication ledger, and partitioned BigQuery analytics.\n- [Production Readiness and Observability Checklist](Production%20Readiness%20and%20Observability%20Checklist.md): Five launch gates for the serverless analytics reference: keyless identity, end-to-end tracing, safe rollout, duplicate-safe consumers, and bounded analytical scans.\n",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -128.29,
+       "y": 126.56,
+       "z": -70.39
+     },
+     {
+       "id": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "label": "BigQuery Partition Pruning Check",
+       "baseName": "BigQuery Partition Pruning Check",
+       "group": "concept",
+       "color": "#34A853",
+       "badge": "Concept",
+       "type": "Attested Computation",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/data",
+         "okf/attested-computation",
+         "observability/query-audit"
+       ],
+       "aliases": [],
+       "inDegree": 9,
+       "outDegree": 7,
+       "degree": 16,
+       "pagerank": 0.4797,
+       "isOrphan": false,
+       "excerpt": "This Attested Computation turns the design rules in BigQuery Partitioning and Clustering into evidence. For each recent single table query against a partitioned table, it compares the bytes the query processed with the logical size of the table it read. A near...",
+       "markdown": "# BigQuery Partition Pruning Check\n\nThis Attested Computation turns the design rules in [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md) into evidence. For each recent single-table query against a partitioned table, it compares the bytes the query processed with the logical size of the table it read. A `scan_ratio` near 1.0 means the query read about as much data as the table holds, so its partition filter, if it had one, pruned almost nothing.[^bq-jobs-view][^bq-table-storage]\n\n## Parameters\n\n| Name | Type | Meaning |\n| :--- | :--- | :--- |\n| `lookback_days` | integer | Trailing window of finished query jobs to audit, counted back from the time of the run. The JOBS view keeps 180 days of history. |\n\nThe weekly check in the [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) corresponds to `lookback_days = 7`; a longer window turns the same output into a trend line.[^bq-jobs-view]\n\n## Receipt and Attestation\n\n- **Executor**: The SQL in the Computation section runs as a BigQuery query job, and the receipt for the run is that job's `job_id` and `total_bytes_billed`.\n- **Attester**: `INFORMATION_SCHEMA.JOBS` records every job in the project, including its query text, final state, and bytes billed. A consumer checks a receipt by looking up its `job_id` in the view and comparing the recorded values. A receipt that does not match is not attested.[^bq-jobs-view]\n- **Permissions**: Reading every user's jobs requires `bigquery.jobs.listAll`, and reading `TABLE_STORAGE` requires table metadata access through `bigquery.tables.get` and `bigquery.tables.list`.[^bq-jobs-view][^bq-table-storage]\n\n## Reading the Results\n\n- **Ratio Near or Above 1.0**: The query read roughly the whole table. Check its filter on the partitioning column first: a filter whose value comes from a subquery, or that mixes in other columns, does not prune.[^bq-query-partitions]\n- **Low Ratio**: Not proof of pruning. BigQuery also reads only the columns a query references, so a narrow query over every partition can still look small. Confirm with the query plan.\n- **Repeat Offenders**: Group the output by `user_email` or `table_path` to find dashboards and scheduled queries that need a constant date filter, then make the filter mandatory with the [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md).\n- **Out of Scope**: Unpartitioned tables such as the [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) never appear, because there is nothing to prune. Neither do queries that join several tables, since their bytes cannot be attributed to one table.\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md)\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n\n# Computation\n\n`​``sql\n-- Rank recent single-table SELECT jobs on partitioned tables by the share of\n-- each table's logical bytes they processed. Replace region-us with the\n-- region that holds your datasets.\nWITH recent_jobs AS (\n  SELECT\n    job_id,\n    user_email,\n    creation_time,\n    total_bytes_processed,\n    total_bytes_billed,\n    referenced_tables[SAFE_OFFSET(0)] AS ref\n  FROM `region-us`.INFORMATION_SCHEMA.JOBS\n  WHERE creation_time >= TIMESTAMP_SUB(CURRENT_TIMESTAMP(), INTERVAL @lookback_days DAY)\n    AND job_type = 'QUERY'\n    AND statement_type = 'SELECT'\n    AND state = 'DONE'\n    AND error_result IS NULL\n    AND cache_hit IS NOT TRUE\n    AND ARRAY_LENGTH(referenced_tables) = 1\n),\npartitioned_tables AS (\n  SELECT\n    project_id,\n    table_schema,\n    table_name,\n    total_partitions,\n    total_logical_bytes\n  FROM `region-us`.INFORMATION_SCHEMA.TABLE_STORAGE\n  WHERE deleted IS NOT TRUE\n    AND total_partitions > 0\n    AND total_logical_bytes > 0\n)\nSELECT\n  j.job_id,\n  j.user_email,\n  j.creation_time,\n  FORMAT('%s.%s.%s', t.project_id, t.table_schema, t.table_name) AS table_path,\n  t.total_partitions,\n  j.total_bytes_processed,\n  j.total_bytes_billed,\n  t.total_logical_bytes,\n  ROUND(SAFE_DIVIDE(j.total_bytes_processed, t.total_logical_bytes), 3) AS scan_ratio\nFROM recent_jobs AS j\nJOIN partitioned_tables AS t\n  ON t.project_id = j.ref.project_id\n  AND t.table_schema = j.ref.dataset_id\n  AND t.table_name = j.ref.table_id\nORDER BY scan_ratio DESC, j.total_bytes_billed DESC\nLIMIT 50;\n`​``",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 40.09,
+       "y": -65.7,
+       "z": -75.46
+     },
+     {
+       "id": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "label": "BigQuery Partitioning and Clustering",
+       "baseName": "BigQuery Partitioning and Clustering",
+       "group": "concept",
+       "color": "#34A853",
+       "badge": "Concept",
+       "type": "concept",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/data",
+         "architecture/analytics",
+         "bigquery/storage-layout"
+       ],
+       "aliases": [],
+       "inDegree": 10,
+       "outDegree": 8,
+       "degree": 18,
+       "pagerank": 0.5189,
+       "isOrphan": false,
+       "excerpt": "Partitioning divides a BigQuery table into segments by a time unit column, ingestion time, or an integer range. Clustering sorts the storage blocks inside each segment by the values of up to four columns. Together they let BigQuery skip data that a query canno...",
+       "markdown": "# BigQuery Partitioning and Clustering\n\nPartitioning divides a [BigQuery](../entities/BigQuery.md) table into segments by a time-unit column, ingestion time, or an integer range. Clustering sorts the storage blocks inside each segment by the values of up to four columns. Together they let BigQuery skip data that a query cannot need, which cuts bytes processed and latency for the filtered reads that dominate analytical workloads.[^bq-partitioned-tables][^bq-clustered-tables]\n\nThis note **extends** [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md) into the storage tier: the services and jobs described there write the events, and this layout decides how cheaply those events can be read back. It **corroborates** the [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md), because requiring a partition filter only pays off when tables are partitioned on the column that queries actually filter. It also **supersedes** the [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md), the full-scan layout it replaced.\n\n## Design Invariants\n\n- **Partition on Event Time**: Partition append-heavy event tables on the event `TIMESTAMP` or `DATE` column, usually by day, so date-bounded queries read only the partitions in range.[^bq-partitioned-tables]\n- **Filter with Constant Expressions**: Partitions are pruned only when the filter on the partitioning column is a constant expression. A filter whose value comes from table data, such as a subquery, forces a scan of every partition. Keep other columns out of the partition filter expression as well.[^bq-query-partitions]\n- **Require Partition Filters**: Set `require_partition_filter = TRUE` on large tables so a query without a usable filter on the partitioning column fails instead of scanning the full history.[^bq-create-partitions]\n- **Expire Old Partitions**: Set `partition_expiration_days` so partitions past their retention period are dropped automatically rather than removed with large `DELETE` statements.[^bq-create-partitions]\n- **Order Clustering Columns Deliberately**: Column order sets the sort precedence. A query that filters on the first clustering column, or on the first and second together, benefits most, while a filter on only a later column benefits less.[^bq-clustered-tables]\n- **Treat Estimates as Upper Bounds**: A dry run reflects partition pruning before execution, but block pruning from clustering is known only after the query runs. Measure the real effect with [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md).[^bq-clustered-tables]\n\n## Reference Table Definition\n\nThis is the layout that the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) specifies for `analytics.events`: daily partitions on `event_ts`, clustering by tenant and then event type, a mandatory partition filter, and a 400-day partition expiry.\n\n`​``sql\nCREATE TABLE analytics.events\n(\n  event_id   STRING    NOT NULL,\n  event_ts   TIMESTAMP NOT NULL,\n  tenant_id  STRING    NOT NULL,\n  event_type STRING    NOT NULL,\n  session_id STRING,\n  payload    JSON\n)\nPARTITION BY DATE(event_ts)\nCLUSTER BY tenant_id, event_type\nOPTIONS (\n  require_partition_filter = TRUE,\n  partition_expiration_days = 400\n);\n`​``\n\nA query that filters on `event_ts >= TIMESTAMP('[..]')` and `tenant_id = 'tenant-042'` reads only the partitions from November 1 onward and, within them, mostly the blocks that hold that tenant.\n\n## Choosing Between the Two\n\n| Need | Partitioning | Clustering |\n| :--- | :--- | :--- |\n| Accurate bytes estimate before the query runs | Yes, from a dry run | No, known only after execution |\n| Lifecycle by date, such as expiration or overwriting one day | Yes | No |\n| Filters on high-cardinality columns | Poor fit | Strong fit |\n| Several filter columns at once | One partitioning column | Up to four columns |\n| Small amount of data per partition, roughly under 10 GB | Avoid finer partitions | Preferred |\n\nLarge event tables often combine both: daily partitions on event time for lifecycle and pruning, and clustering on the tenant and event type keys that dashboards filter.[^bq-partitioned-tables]\n\n## Related Notes\n\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) (deprecated predecessor)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 313.52,
+       "y": 20.73,
+       "z": 54.13
+     },
+     {
+       "id": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "label": "Cloud Run Serverless Containers",
+       "baseName": "Cloud Run Serverless Containers",
+       "group": "concept",
+       "color": "#34A853",
+       "badge": "Concept",
+       "type": "concept",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/compute",
+         "architecture/serverless",
+         "architecture/containers"
+       ],
+       "aliases": [],
+       "inDegree": 10,
+       "outDegree": 12,
+       "degree": 22,
+       "pagerank": 0.4524,
+       "isOrphan": false,
+       "excerpt": "Cloud Run runs a container image in one of two shapes. A service answers HTTP, gRPC, WebSocket, and event push requests on a managed HTTPS endpoint. A job runs one or more tasks to completion and then exits. Google Cloud provisions the instances, terminates TL...",
+       "markdown": "# Cloud Run Serverless Containers\n\n[Cloud Run](../entities/Cloud%20Run.md) runs a container image in one of two shapes. A **service** answers HTTP, gRPC, WebSocket, and event-push requests on a managed HTTPS endpoint. A **job** runs one or more tasks to completion and then exits. Google Cloud provisions the instances, terminates TLS, and scales capacity, so there are no clusters, node pools, or load balancers to operate.[^run-overview]\n\n## Request Flow\n\n`​``mermaid\nflowchart LR\n  Client[\"Client or webhook\"] --> Endpoint[\"HTTPS endpoint\"]\n  Endpoint -->|\"stable share\"| Stable[\"Revision 12 (stable)\"]\n  Endpoint -->|\"canary share\"| Canary[\"Revision 13 (canary)\"]\n  Stable --> Topic[\"Pub/Sub topic\"]\n  Canary --> Topic\n  Scheduler[\"Cloud Scheduler\"] --> Job[\"Cloud Run job\"]\n  Job --> Warehouse[(\"BigQuery\")]\n`​``\n\n## Key Architectural Properties\n\n- **Container Contract**: A service container listens on the port named in the `PORT` environment variable. Its writable file system lives in memory and disappears with the instance, so durable state belongs in a managed store.[^run-contract]\n- **Request-Driven Autoscaling**: Cloud Run adds instances as request concurrency and CPU utilization climb, and removes them as traffic falls, down to zero unless minimum instances are set. Minimum instances trade idle capacity for fewer cold starts.[^run-autoscaling]\n- **Bounded Fan-Out**: A maximum instance count caps how far a revision scales, which protects downstream systems with fixed connection budgets such as [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).[^run-max-instances]\n- **Concurrency per Instance**: One instance serves many requests at once, up to 1,000. Lower the limit for CPU-heavy or non-thread-safe code and raise it for I/O-bound handlers.[^run-concurrency]\n- **Immutable Revisions**: Every deployment creates a new revision. Traffic can be split across revisions by percentage, sent to a tagged revision for testing, or moved back to a known-good revision in one step, which is the basis of [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).[^run-traffic]\n- **Jobs for Batch Work**: Jobs run parallel tasks to completion, so scheduled exports and backfills can reuse the service's container image and identity model.[^run-jobs]\n- **Keyless Service Identity**: Each service or job runs as an IAM service account, and client libraries fetch short-lived tokens from the metadata server. Give every service its own least-privilege account and keep JSON keys out of the image, as described in [Workload Identity Federation](Workload%20Identity%20Federation.md).[^run-identity]\n\n## When to Use It\n\n- **Good Fit**: Stateless APIs, webhook receivers, push handlers for [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md), and scheduled batch jobs whose state lives in [BigQuery](../entities/BigQuery.md), [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), or another managed store.\n- **Poor Fit**: Workloads that need the Kubernetes API, custom operators, DaemonSets, or StatefulSets with persistent volumes. Run those on [GKE Autopilot](GKE%20Autopilot.md), and settle borderline cases with the [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md).\n- **Downstream Storage**: Rows that services and jobs write should land in tables designed with [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md), so analytical reads stay bounded as history grows.\n\n## Related Notes\n\n- [Cloud Run](../entities/Cloud%20Run.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md)\n- [Workload Identity Federation](Workload%20Identity%20Federation.md)\n- [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md)\n- [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 164.85,
+       "y": 106.29,
+       "z": -18.98
+     },
+     {
+       "id": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "label": "Event-Driven PubSub Pipelines",
+       "baseName": "Event-Driven PubSub Pipelines",
+       "group": "concept",
+       "color": "#34A853",
+       "badge": "Concept",
+       "type": "concept",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/messaging",
+         "architecture/event-driven",
+         "reliability/backpressure"
+       ],
+       "aliases": [],
+       "inDegree": 14,
+       "outDegree": 10,
+       "degree": 24,
+       "pagerank": 0.6468,
+       "isOrphan": false,
+       "excerpt": "An event driven pipeline puts a Pub/Sub topic between the services that produce events and the services that act on them. Producers publish and move on. Each subscription attached to the topic receives the topic's messages and lets its consumer work at its own...",
+       "markdown": "# Event-Driven PubSub Pipelines\n\nAn event-driven pipeline puts a [Pub/Sub](../entities/Cloud%20PubSub.md) topic between the services that produce events and the services that act on them. Producers publish and move on. Each subscription attached to the topic receives the topic's messages and lets its consumer work at its own pace, so a slow or failing consumer holds back neither ingestion nor the other subscriptions.[^pubsub-overview]\n\n## Pipeline Shape\n\nThe diagram follows the pipeline in the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md): one topic, a push subscription for a stateless loader, and an ordered pull subscription for a stateful sessionizer.\n\n`​``mermaid\nflowchart LR\n  Ingest[\"Ingest API (Cloud Run)\"] -->|\"publish, ordering key = session ID\"| Topic[\"events-raw topic\"]\n  Topic --> PushSub[\"loader-push subscription\"]\n  Topic --> PullSub[\"sessionizer-pull subscription (ordered)\"]\n  PushSub -->|\"HTTPS POST with OIDC token\"| Loader[\"Loader (Cloud Run)\"]\n  PullSub -->|\"streaming pull with flow control\"| Sessionizer[\"Sessionizer (GKE Autopilot)\"]\n  Loader --> Events[(\"BigQuery analytics.events\")]\n  Sessionizer --> Sessions[(\"BigQuery analytics.sessions\")]\n  PushSub -.->|\"after 5 failed deliveries\"| Dead[\"events-dead-letter topic\"]\n  PullSub -.-> Dead\n`​``\n\n## Pull Versus Push Delivery\n\n| Aspect | Pull subscription | Push subscription |\n| :--- | :--- | :--- |\n| Who starts delivery | The subscriber client requests messages | Pub/Sub sends an HTTPS POST to an endpoint |\n| Flow control | The client caps outstanding messages and bytes | Pub/Sub grows or shrinks a push window based on endpoint success |\n| Acknowledgement | Explicit ack, with deadlines extended by the client library | A successful HTTP response acknowledges the message |\n| Exactly-once delivery | Supported, including StreamingPull | Not supported |\n| Typical consumer | Long-running workers on [GKE Autopilot](GKE%20Autopilot.md) | Request-driven handlers on [Cloud Run](Cloud%20Run%20Serverless%20Containers.md) |\n\n- **Choose Pull** when consumers need high throughput, exactly-once delivery, or tight control over how much work is in flight.[^pubsub-pull][^pubsub-exactly-once]\n- **Choose Push** when the consumer is an HTTPS service that should scale with message volume. Keep the endpoint private and have the subscription attach a Google-signed OpenID Connect token for a dedicated service account that holds only the invoker role.[^pubsub-push][^pubsub-push-auth]\n- **Skip the Consumer** when messages only need to land in [BigQuery](../entities/BigQuery.md): a BigQuery subscription writes messages to an existing table as they arrive, with no subscriber code to run.[^pubsub-bigquery]\n\n## Ordering Keys\n\nMessages that share an ordering key, such as a session or account ID, arrive in publish order when they are published in the same region and the subscription has message ordering enabled. Plan for the trade-offs:[^pubsub-ordering]\n\n- **Throughput per Key**: Publishing on any single ordering key is limited to 1 MBps, so prefer high-cardinality keys over one global key.\n- **Ordering Is per Subscription**: Only subscriptions with ordering enabled preserve order. Other subscriptions on the same topic receive the same messages without that guarantee.\n- **Cascading Redelivery**: Redelivering one message also redelivers every later message for that key, even ones already acknowledged, so ordered consumers must be idempotent.\n- **Head-of-Line Blocking**: Unacknowledged messages for one key can delay delivery for other keys. Keep handlers fast, and note that dead-letter forwarding is best effort when combined with ordering.\n\n## Acknowledgement, Retries, and Dead Letters\n\n- **At-Least-Once by Default**: Every subscription type delivers at least once, with no ordering guarantee unless ordering is enabled. A message that is not acknowledged within its ack deadline (10 seconds by default, up to 600 seconds) is delivered again, so consumers must tolerate duplicates. The [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) pattern makes that safe.[^pubsub-subscriptions][^pubsub-properties]\n- **Retry with Backoff**: A retry policy with exponential backoff spaces out redeliveries after negative acknowledgements or expired deadlines instead of retrying immediately.[^pubsub-properties]\n- **Dead-Letter Topics**: After a configurable number of delivery attempts, from 5 to 100, Pub/Sub forwards the message to a dead-letter topic, where it can be inspected and replayed without blocking the main flow.[^pubsub-dead-letter]\n\n## Backpressure\n\n- **Pull Consumers**: Flow control caps outstanding messages and bytes per client. When a limit is reached, the client library stops requesting messages until work drains, and the backlog waits in the subscription.[^pubsub-flow-control]\n- **Push Consumers**: Pub/Sub sizes concurrent push requests with a slow-start algorithm, widening the push window on success and narrowing it on failure. A run of negative acknowledgements triggers a push backoff that pauses delivery briefly.[^pubsub-push]\n- **Bound the Handler**: Cap the [Cloud Run](../entities/Cloud%20Run.md) handler with a maximum instance count so a surge cannot exhaust connections to [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md).[^run-max-instances]\n- **Watch the Backlog**: Alert on the age of the oldest unacknowledged message, not only on message counts, because age shows directly when consumers fall behind.[^pubsub-monitoring]\n\n## Related Notes\n\n- [Cloud PubSub](../entities/Cloud%20PubSub.md)\n- [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 130.37,
+       "y": -189.0,
+       "z": 13.45
+     },
+     {
+       "id": "wiki/concepts/GKE Autopilot.md",
+       "label": "GKE Autopilot",
+       "baseName": "GKE Autopilot",
+       "group": "concept",
+       "color": "#34A853",
+       "badge": "Concept",
+       "type": "concept",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/kubernetes",
+         "architecture/containers",
+         "operations/managed-infrastructure"
+       ],
+       "aliases": [],
+       "inDegree": 9,
+       "outDegree": 8,
+       "degree": 17,
+       "pagerank": 0.3678,
+       "isOrphan": false,
+       "excerpt": "GKE Autopilot is a mode of operation for Google Kubernetes Engine in which Google Cloud runs the nodes. It sizes capacity from the resource requests in your Pod specifications and manages node configuration, autoscaling, upgrades, and security constraints. Tea...",
+       "markdown": "# GKE Autopilot\n\nGKE Autopilot is a mode of operation for [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) in which Google Cloud runs the nodes. It sizes capacity from the resource requests in your Pod specifications and manages node configuration, autoscaling, upgrades, and security constraints. Teams keep the full Kubernetes API but own workloads rather than virtual machines.[^autopilot-overview][^autopilot-comparison]\n\n## Operating Model\n\n- **Pod-Centric Capacity**: Autopilot configures nodes from the requests your containers declare. It assigns default requests to containers that omit them and enforces minimum and maximum values that depend on the compute class or hardware a Pod asks for, so explicit requests keep scheduling predictable.[^autopilot-requests]\n- **Hardened by Default**: Autopilot blocks privileged containers (apart from verified partner tooling) and SSH access to nodes, and enables Workload Identity Federation for GKE so Pods cannot read sensitive node metadata. Pods reach Google Cloud APIs with short-lived tokens instead of exported keys, as covered in [Workload Identity Federation](Workload%20Identity%20Federation.md).[^autopilot-security]\n- **Managed Upgrades**: Every Autopilot cluster is enrolled in a release channel, Regular by default, and Google Cloud upgrades the control plane and nodes within the maintenance windows and exclusions you set.[^autopilot-overview][^gke-release-channels]\n- **Regional and Shielded**: Autopilot clusters are regional, with Shielded GKE Nodes and Secure Boot preconfigured.[^autopilot-comparison]\n\n## Compute Selection Guide\n\n| Criterion | [Cloud Run](Cloud%20Run%20Serverless%20Containers.md) | GKE Autopilot |\n| :--- | :--- | :--- |\n| Unit of deployment | Service revision or job | Pod, Deployment, StatefulSet, or Job |\n| API surface | Cloud Run Admin API and service YAML | Full Kubernetes API, CRDs, and operators |\n| Scaling signal | Request concurrency and CPU, down to zero | Pod autoscalers, with nodes provisioned from Pod requests |\n| State | External stores only | StatefulSets with persistent volumes |\n| Networking controls | Ingress settings, IAM invoker checks, VPC egress | Services, Gateway API, and network policies |\n| Workload identity | Service account attached to the service | Kubernetes ServiceAccount through Workload Identity Federation for GKE |\n| Best fit | Stateless APIs, push handlers, batch jobs | Long-running services, sidecar-heavy Pods, Kubernetes-native tooling |\n\nThe [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) turns these criteria into a decision path. Many platforms run both. In the [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md), the ingest API and loader run on [Cloud Run](../entities/Cloud%20Run.md), while the sessionizer runs on Autopilot because it holds open sessions in memory, keeps a long-lived streaming pull connection, and scales on subscription backlog rather than request rate.\n\n## Related Notes\n\n- [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md)\n- [Workload Identity Federation](Workload%20Identity%20Federation.md)\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md)\n- [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 56.43,
+       "y": -10.63,
+       "z": -117.6
+     },
+     {
+       "id": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "label": "Legacy Unpartitioned Daily Batch Table",
+       "baseName": "Legacy Unpartitioned Daily Batch Table",
+       "group": "concept",
+       "color": "#34A853",
+       "badge": "Concept",
+       "type": "concept",
+       "status": "deprecated",
+       "updated": "",
+       "tags": [
+         "gcp/data",
+         "lifecycle/deprecated",
+         "anti-pattern/full-table-scan"
+       ],
+       "aliases": [],
+       "inDegree": 8,
+       "outDegree": 5,
+       "degree": 13,
+       "pagerank": 0.4053,
+       "isOrphan": false,
+       "excerpt": "[!WARNING] Deprecated This layout is superseded by BigQuery Partitioning and Clustering. The note stays in the vault so that older runbooks and queries that mention it still resolve, and so that the migration path below is easy to find. In this layout, a night...",
+       "markdown": "# Legacy Unpartitioned Daily Batch Table\n\n> [!WARNING] Deprecated\n> This layout is superseded by [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md). The note stays in the vault so that older runbooks and queries that mention it still resolve, and so that the migration path below is easy to find.\n\nIn this layout, a nightly batch job loads the previous day's export into a single unpartitioned [BigQuery](../entities/BigQuery.md) table, appending each day's rows and occasionally reloading the whole table. A common variant writes one table per day, such as `events_20261117`, and queries them with wildcard tables. Both work while data is small. Neither scales.\n\nThe [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md) records a concrete case: `analytics.events_daily_batch`, three years of nightly appends that every query read in full, retired in favor of the day-partitioned `analytics.events` table fed by streaming.\n\n## Why It Was Retired\n\n- **Every Query Scans Everything**: Without a partitioning column there is nothing to prune, so a query for yesterday's events reads the full history and bytes processed grow with every nightly load.[^bq-partitioned-tables]\n- **No Partition Filter Enforcement**: `require_partition_filter` applies only to partitioned tables, so nothing stops a dashboard from running full scans. The [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) treats this layout as a violation.[^bq-create-partitions]\n- **Retention Means Rewrites**: Removing old data takes `DELETE` statements over the whole table instead of letting partitions expire on their own.\n- **Reloads Are Not Idempotent**: Rerunning a failed night appends the same rows a second time unless the job deletes them first, because there is no single partition to overwrite.\n- **Date-Sharded Variant**: Per-day tables make BigQuery keep a separate schema and metadata for each shard, and may require a permission check on every table a query touches, which adds query overhead. Partitioned tables perform better.[^bq-partitioned-tables]\n\n## Migration Path\n\n1. **Backfill the Replacement**: Copy history into a partitioned and clustered table with `INSERT ... SELECT` from the legacy table, or create one with `CREATE TABLE ... PARTITION BY ... CLUSTER BY ... AS SELECT`, following [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md). Set `require_partition_filter` and a partition expiration from day one.[^bq-create-partitions]\n2. **Convert Shards**: For the date-sharded variant, the `bq partition` command converts a set of shards into a single ingestion-time partitioned table.[^bq-create-partitions]\n3. **Keep Readers Working**: Repoint dashboards to a compatibility view, such as `analytics.events_daily_batch_v`, that selects from the new table. Queries through the view must now carry a date filter.\n4. **Run Side by Side**: Keep both tables for a validation window, compare daily row counts, and confirm pruning with [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md).\n5. **Retire the Batch Load**: Stop the nightly load, then delete the legacy table. If a batch feed has to stay, point it at the day's partition with a partition decorator and load with `--replace=true`, so a rerun overwrites that one day instead of duplicating it.[^bq-load-partitions]\n\n## Related Notes\n\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md) (replacement)\n- [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md)\n- [BigQuery](../entities/BigQuery.md)\n- [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 203.07,
+       "y": -247.54,
+       "z": -33.34
+     },
+     {
+       "id": "wiki/concepts/Workload Identity Federation.md",
+       "label": "Workload Identity Federation",
+       "baseName": "Workload Identity Federation",
+       "group": "concept",
+       "color": "#34A853",
+       "badge": "Concept",
+       "type": "concept",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/security",
+         "security/identity",
+         "security/keyless"
+       ],
+       "aliases": [],
+       "inDegree": 14,
+       "outDegree": 7,
+       "degree": 21,
+       "pagerank": 0.6361,
+       "isOrphan": false,
+       "excerpt": "A service account key is a long lived bearer credential: anyone who copies the JSON file can act as that service account until someone notices and revokes the key. Keyless authentication removes the file. Each workload proves who it is with a credential its pl...",
+       "markdown": "# Workload Identity Federation\n\nA service account key is a long-lived bearer credential: anyone who copies the JSON file can act as that service account until someone notices and revokes the key. Keyless authentication removes the file. Each workload proves who it is with a credential its platform already issues, and Google Cloud trades that credential for a short-lived access token.[^iam-key-practices]\n\n- **On Google Cloud Runtimes**: [Cloud Run](../entities/Cloud%20Run.md) and similar platforms do this for you. The workload runs as an attached service account, and the metadata server issues its tokens.[^run-identity]\n- **Everywhere Else**: For [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) Pods and workloads outside Google Cloud, Workload Identity Federation does the trade. The workload presents a Kubernetes ServiceAccount token, an OIDC token, or a SAML assertion to the Security Token Service, which verifies it and returns a federated token under the OAuth 2.0 token exchange specification.[^iam-wif]\n\n## How the Exchange Works\n\n`​``mermaid\nflowchart LR\n  subgraph Workloads[\"Workloads\"]\n    Run[\"Cloud Run service\"]\n    Pod[\"GKE Pod\"]\n    Ext[\"CI or on-premises job\"]\n  end\n  Run -->|\"metadata server\"| Token[\"Short-lived access token\"]\n  Pod -->|\"GKE metadata server and STS\"| Token\n  Ext -->|\"OIDC or SAML token to STS\"| Token\n  Token --> APIs[\"Google Cloud APIs\"]\n  Token --> SQL[\"Cloud SQL IAM database login\"]\n`​``\n\n1. **Trust**: A workload identity pool trusts an identity provider. Attribute mappings translate claims in the provider's tokens into Google Cloud attributes, and an attribute condition, written in CEL, rejects any credential whose attributes do not match.[^iam-wif]\n2. **Exchange**: The workload sends its token to the Security Token Service and receives a short-lived federated token in return.[^iam-wif]\n3. **Authorize**: IAM roles are granted to the federated principal directly, or the principal is allowed to impersonate a service account. Neither path involves an exported key.[^iam-wif]\n\n## Keyless Paths by Runtime\n\n| Runtime | Keyless mechanism | Identity that IAM sees |\n| :--- | :--- | :--- |\n| [Cloud Run](../entities/Cloud%20Run.md) service or job | Attached service account, tokens from the metadata server | The attached service account |\n| [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md) Pod | Workload Identity Federation for GKE, enabled by default on [GKE Autopilot](GKE%20Autopilot.md) | A principal for the Kubernetes ServiceAccount, or a service account it impersonates |\n| CI/CD or on-premises job | Workload identity pool with an OIDC or SAML 2.0 provider | A federated principal built from mapped token attributes |\n| [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) login | Automatic IAM database authentication through the Cloud SQL Auth Proxy or a language connector | An IAM database user named after the service account |\n\n- **Cloud Run**: Give each service and job its own user-managed service account instead of the Compute Engine default account, and never point `GOOGLE_APPLICATION_CREDENTIALS` at a key file. Client libraries request tokens from the instance metadata server automatically.[^run-identity]\n- **GKE**: Enabling the feature creates a fixed workload identity pool named `PROJECT_ID.svc.id.goog`. Grant roles to principals such as `principal://iam.googleapis.com/projects/PROJECT_NUMBER/locations/global/workloadIdentityPools/PROJECT_ID.svc.id.goog/subject/ns/NAMESPACE/sa/KSA_NAME`. The GKE metadata server on every node intercepts credential requests from Pods and obtains tokens for the Pod's Kubernetes ServiceAccount rather than the node's service account.[^gke-wif]\n- **Deployment Pipelines**: Federate the CI/CD system's OIDC tokens and pin attribute conditions to the exact repository and branch, so the pipeline needs no long-lived deploy key.[^iam-wif-pipelines]\n- **Cloud SQL for PostgreSQL**: With automatic IAM database authentication, the connector requests and refreshes one-hour OAuth 2.0 access tokens and presents them in place of a password. A service account's database user is its email without the `.gserviceaccount.com` suffix, for example `events-loader@my-project.iam`.[^sql-iam-auth]\n\n## SPIFFE Identities for Workload-to-Workload mTLS\n\nFederation covers calls to Google Cloud APIs. For calls between workloads, managed workload identities, which are built on SPIFFE and in Preview for GKE at the time of writing, provision X.509 credentials and trust anchors from Certificate Authority Service so services can authenticate each other over mutual TLS. A GKE workload's SPIFFE ID uses the same pool as its trust domain, in the form `spiffe://PROJECT_ID.svc.id.goog/ns/NAMESPACE/sa/KSA_NAME`. The identity a Pod presents to Google Cloud APIs and the identity it presents to its peers therefore stay aligned, and neither depends on a shared secret.[^managed-wi]\n\n## Guardrails\n\n- **Block Key Creation**: Enforce the `iam.managed.disableServiceAccountKeyCreation` organization policy constraint so new keys cannot be created, then find and delete the keys that already exist.[^org-policy-keys][^iam-key-practices]\n- **Constrain Federation**: Write attribute conditions that pin the exact repository, branch, or workload, so a token from an unrelated user of the same identity provider cannot be exchanged.[^iam-wif]\n- **One Identity per Workload**: Give each application its own single-purpose service account so audit logs stay attributable and a compromised workload cannot borrow another workload's permissions.[^iam-sa-practices]\n\n## Related Notes\n\n- [Cloud Run](../entities/Cloud%20Run.md)\n- [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md)\n- [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md)\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md)\n- [GKE Autopilot](GKE%20Autopilot.md)\n- [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 383.15,
+       "y": -55.16,
+       "z": -110.41
+     },
+     {
+       "id": "wiki/concepts/index.md",
+       "label": "Core Concepts",
+       "baseName": "index",
+       "group": "anchor",
+       "color": "#EA4335",
+       "badge": "Anchor",
+       "type": "anchor",
+       "status": "stable",
+       "updated": "",
+       "tags": [],
+       "aliases": [],
+       "inDegree": 1,
+       "outDegree": 9,
+       "degree": 10,
+       "pagerank": 0.0188,
+       "isOrphan": false,
+       "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery Partition Pruning Check: Attested BigQuery SQL computation that ranks recent single table queries on partitioned tables by the share of the table they scanned, exposing partition filte...",
+       "markdown": "# Core Concepts\n\nOKF v0.3 subdirectory index for `wiki/concepts/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery Partition Pruning Check](BigQuery%20Partition%20Pruning%20Check.md): Attested BigQuery SQL computation that ranks recent single-table queries on partitioned tables by the share of the table they scanned, exposing partition filters that fail to prune.\n- [BigQuery Partitioning and Clustering](BigQuery%20Partitioning%20and%20Clustering.md): Table layout techniques in BigQuery that divide data by a partitioning column and sort storage blocks by clustering columns, so filtered queries read less data and finish faster.\n- [Cloud Run Serverless Containers](Cloud%20Run%20Serverless%20Containers.md): Request-driven container platform that runs stateless services and run-to-completion jobs on Google Cloud, scaling from zero without cluster operations.\n- [Event-Driven PubSub Pipelines](Event-Driven%20PubSub%20Pipelines.md): Design principles for decoupling producers and consumers with Pub/Sub topics and subscriptions, covering pull and push delivery, ordering keys, acknowledgement, dead-lettering, and backpressure.\n- [GKE Autopilot](GKE%20Autopilot.md): Mode of Google Kubernetes Engine in which Google Cloud provisions, scales, upgrades, and hardens the nodes, so teams operate Kubernetes workloads rather than virtual machines.\n- [Legacy Unpartitioned Daily Batch Table](Legacy%20Unpartitioned%20Daily%20Batch%20Table.md): Deprecated BigQuery layout in which a nightly batch job appends each day's export to one unpartitioned table, forcing full-table scans; superseded by partitioned and clustered tables.\n- [Workload Identity Federation](Workload%20Identity%20Federation.md): Keyless authentication in which workloads trade platform-issued OIDC, SAML, or Kubernetes credentials for short-lived Google Cloud tokens instead of storing service account JSON keys.\n",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 162.74,
+       "y": -54.45,
+       "z": 72.93
+     },
+     {
+       "id": "wiki/entities/BigQuery.md",
+       "label": "BigQuery",
+       "baseName": "BigQuery",
+       "group": "entity",
+       "color": "#4285F4",
+       "badge": "Entity",
+       "type": "entity",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/analytics",
+         "gcp/bigquery",
+         "entity/product"
+       ],
+       "aliases": [],
+       "inDegree": 17,
+       "outDegree": 12,
+       "degree": 29,
+       "pagerank": 0.9249,
+       "isOrphan": false,
+       "excerpt": "BigQuery is Google Cloud's fully managed data platform for analytics. Its serverless architecture lets you query data with SQL without managing infrastructure, and its compute and storage layers are separate, so each can allocate resources without affecting th...",
+       "markdown": "# BigQuery\n\n**BigQuery** is Google Cloud's fully managed data platform for analytics. Its serverless architecture lets you query data with SQL without managing infrastructure, and its compute and storage layers are separate, so each can allocate resources without affecting the other.[^bq-overview]\n\n## Key Capabilities\n\n- **Partitioned tables**: A table can be divided into partitions by a time-unit column, by ingestion time, or by an integer range. When a query filters on the partitioning column, BigQuery scans the matching partitions and skips the rest, a process called pruning.[^bq-partitioned-tables]\n- **Clustered tables**: Data is sorted in storage blocks by up to four clustering columns, so queries that filter or aggregate on those columns scan only the relevant blocks. The order of the columns matters.[^bq-clustered-tables]\n- **Streaming ingestion**: The Storage Write API appends rows over a streaming connection. Its default stream gives at-least-once semantics, and application-created streams add exactly-once writes through stream offsets.[^bq-write-api]\n- **Job metadata as data**: The `INFORMATION_SCHEMA.JOBS` view returns one row per job, including the submitting user and the bytes processed, and keeps 180 days of history.[^bq-jobs-view]\n- **Access control with IAM**: Roles can be granted on projects, datasets, tables, and views.[^bq-access-control]\n\n## Role in the Reference Architecture\n\nBigQuery is the analytical store in the design brief and the subject of the governance notes. The settings below come from those two sources.[^design-brief][^governance-notes]\n\n| Decision | Setting | Stated in |\n| :--- | :--- | :--- |\n| Partitioning | Daily, on `event_ts` | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Clustering | `tenant_id`, then `event_type` | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Ingestion | Storage Write API appends from the loader | [Design brief](../sources/Event%20Analytics%20Design%20Brief%20Summary.md) |\n| Partition filter | Required on every partitioned table in the `analytics` dataset | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n| Retention | Raw event partitions expire after 400 days | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n| Verification | Weekly pruning check over the last 7 days of jobs | [Governance notes](../sources/BigQuery%20Governance%20Notes%20Summary.md) |\n\nThree notes build on this table layout. [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) explains it, [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md) enforces it, and [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md) measures whether queries benefit from it. The table it replaces is described in [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md).\n\n## Operating Notes\n\n- **Expect duplicates upstream**: Delivery into the events table is at-least-once. Consumers that need exact counts read through a view that keeps one row per `event_id`.[^design-brief] See [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Grant to groups, write as services**: Analysts read through group grants at dataset level, and only pipeline service accounts can write.[^governance-notes]\n- **Protect personal columns**: The governance notes put policy tags on user-level columns and row-level policies on tenant-facing reports.[^governance-notes]\n- **Label for attribution**: Datasets and query jobs carry `team`, `env`, and `data_domain` labels, so the job history can be grouped by owner.[^governance-notes]\n- **Know the upstream path**: Events reach BigQuery from [Pub/Sub](Cloud%20PubSub.md) through a loader on [Cloud Run](Cloud%20Run.md). See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n\n## Related Notes\n\n- Concepts: [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md), [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md)\n- Pattern: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- Sources: [BigQuery Governance Notes Summary](../sources/BigQuery%20Governance%20Notes%20Summary.md), [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -313.33,
+       "y": -220.18,
+       "z": -40.75
+     },
+     {
+       "id": "wiki/entities/Cloud PubSub.md",
+       "label": "Cloud PubSub",
+       "baseName": "Cloud PubSub",
+       "group": "entity",
+       "color": "#4285F4",
+       "badge": "Entity",
+       "type": "entity",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/messaging",
+         "architecture/event-driven",
+         "entity/product"
+       ],
+       "aliases": [],
+       "inDegree": 14,
+       "outDegree": 10,
+       "degree": 24,
+       "pagerank": 0.6799,
+       "isOrphan": false,
+       "excerpt": "Pub/Sub is Google Cloud's asynchronous messaging service. It decouples the services that produce messages from the services that process them: publishers send messages to a topic, and subscribers receive them through subscriptions.[^pubsub overview] The produc...",
+       "markdown": "# Cloud PubSub\n\n**Pub/Sub** is Google Cloud's asynchronous messaging service. It decouples the services that produce messages from the services that process them: publishers send messages to a topic, and subscribers receive them through subscriptions.[^pubsub-overview] The product name is written Pub/Sub. This note is titled `Cloud PubSub` only because a file name cannot contain a slash.\n\n## Delivery Model\n\nA subscription's type decides how messages reach the consumer.[^pubsub-subscriptions]\n\n| Subscription type | How messages arrive | Consumer in the design brief |\n| :--- | :--- | :--- |\n| Push | Pub/Sub sends each message as an HTTPS request to a configured endpoint | Loader on [Cloud Run](Cloud%20Run.md) |\n| Pull | The subscriber client requests messages from Pub/Sub | Sessionizer on [GKE](Google%20Kubernetes%20Engine.md) |\n| Export | Pub/Sub writes messages directly to a destination such as a [BigQuery](BigQuery.md) table | Considered, not adopted |\n\nWith push delivery, the endpoint acknowledges a message by returning an HTTP success status. Any other response tells Pub/Sub to send the message again.[^pubsub-push]\n\n## Key Capabilities\n\n- **At-least-once by default**: Every subscription type delivers each message at least once, with no ordering guarantee unless you enable one. Consumers have to tolerate duplicates.[^pubsub-subscriptions]\n- **Ordering keys**: When ordering is enabled on a subscription, messages that share an ordering key and are published in the same region arrive in the order they were published. Publish throughput per ordering key is limited.[^pubsub-ordering]\n- **Dead-letter topics**: After a configured maximum number of delivery attempts (between 5 and 100), Pub/Sub forwards the message to a separate topic. The count is approximate, so treat it as a threshold and not an exact promise.[^pubsub-dead-letter]\n- **Exactly-once delivery**: Pull subscriptions can enable exactly-once delivery within a cloud region. Push and export subscriptions do not support it.[^pubsub-exactly-once]\n- **Replay**: Seeking a subscription to a snapshot or a timestamp replays previously acknowledged messages or purges a backlog in bulk.[^pubsub-replay]\n\n## Role in the Reference Architecture\n\nIn the design brief, Pub/Sub is the durable buffer between the ingest API and its consumers.[^design-brief]\n\n- **One topic, two subscriptions**: `events-raw` feeds a push subscription for the loader and a pull subscription, ordered by session ID, for the sessionizer.\n- **Success means published**: The ingest API returns a success status only after the publish call is acknowledged. The no-loss goal rests on this.\n- **Five attempts, then aside**: Both subscriptions forward a message to a dead-letter topic after five failed deliveries, and a separate subscription keeps those messages for inspection and replay.\n- **Trace context in attributes**: The publisher copies W3C trace context into message attributes so consumers can continue the trace. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\nThe trade-offs between push and pull are covered in [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md). The consumer-side contract is covered in [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n\n## Operating Notes\n\n- **Design for redelivery first**: The brief relies on an idempotency key and leaves exactly-once delivery as an open question for the pull subscription.[^design-brief]\n- **Keep ordering keys fine-grained**: A key that carries too much traffic becomes a bottleneck. The brief flags hot keys as a risk that needs a load test.[^design-brief]\n- **Watch the dead-letter topic**: Messages that land there are the ones the pipeline could not process. See [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md).\n- **Publish and subscribe without keys**: Publishers and subscribers authenticate with runtime identities. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Related Notes\n\n- Concept: [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md)\n- Pattern: [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -112.64,
+       "y": -219.74,
+       "z": 79.55
+     },
+     {
+       "id": "wiki/entities/Cloud Run.md",
+       "label": "Cloud Run",
+       "baseName": "Cloud Run",
+       "group": "entity",
+       "color": "#4285F4",
+       "badge": "Entity",
+       "type": "entity",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/compute",
+         "gcp/serverless",
+         "entity/product"
+       ],
+       "aliases": [],
+       "inDegree": 16,
+       "outDegree": 14,
+       "degree": 30,
+       "pagerank": 0.8023,
+       "isOrphan": false,
+       "excerpt": "Cloud Run is a managed compute platform that runs containers without requiring you to create a cluster or manage infrastructure. The resource types this vault refers to are services , which respond to HTTP requests and events, and jobs , which run tasks to com...",
+       "markdown": "# Cloud Run\n\n**Cloud Run** is a managed compute platform that runs containers without requiring you to create a cluster or manage infrastructure. The resource types this vault refers to are *services*, which respond to HTTP requests and events, and *jobs*, which run tasks to completion. Cloud Run also offers worker pools for always-on, pull-based background work.[^run-overview]\n\n## Key Capabilities\n\n- **Request-driven autoscaling**: A service adds container instances as load rises and removes them as it falls, down to zero when the service is idle. Minimum and maximum instance limits bound that range.[^run-autoscaling]\n- **Concurrency per instance**: One instance can serve many requests at the same time. The limit is configurable up to 1,000 concurrent requests per instance.[^run-concurrency]\n- **Revisions and traffic control**: You choose which revisions receive traffic and in what percentages. That one mechanism covers gradual rollouts, traffic splits, and rollbacks.[^run-rollouts]\n- **Per-service identity**: Each service runs as a service account. Client libraries fetch short-lived access tokens for it from the instance metadata server, so no key file ships with the container.[^run-identity]\n- **Event delivery over HTTP**: A Pub/Sub push subscription can call a Cloud Run service directly, which turns an ordinary HTTP handler into an event consumer.[^run-pubsub]\n\n## Role in the Reference Architecture\n\nIn the event analytics design brief, two of the three components run on Cloud Run.[^design-brief]\n\n| Component | Trigger | Scales with | Related pattern |\n| :--- | :--- | :--- | :--- |\n| Ingest API | HTTPS requests from clients | Request concurrency | [Canary rollout](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md) |\n| Loader | Push delivery from [Pub/Sub](Cloud%20PubSub.md) | Delivery rate | [Idempotent consumer](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) |\n\nThe brief keeps two ingest instances warm during business hours and lets the service scale to zero overnight. The third component, a stateful sessionizer, runs on [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md) instead. The brief's rule is to start on Cloud Run and move a component only when it needs something Cloud Run does not offer for that workload shape. [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) generalizes that rule.\n\n## Operating Notes\n\n- **Keep services stateless**: Idle instances can be removed at any time, so anything that must survive belongs in an external store such as [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md) or [BigQuery](BigQuery.md).\n- **Protect downstream limits**: Fast scale-out multiplies database connections. The brief caps the loader's maximum instance count and keeps a small connection pool per instance.[^design-brief]\n- **Acknowledge after the work is durable**: For push delivery, the HTTP status is the acknowledgement. Return success only once the write has succeeded. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n- **Roll out in steps**: The brief moves traffic to a new revision at 5, 25, 50, and 100 percent, with a hold at each step.[^design-brief] See [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **Continue the trace**: Pass the incoming trace context on every outbound call. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n- **Stay keyless**: The attached service identity is one case of the model described in [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Related Notes\n\n- Concept: [Cloud Run Serverless Containers](../concepts/Cloud%20Run%20Serverless%20Containers.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -88.98,
+       "y": -146.6,
+       "z": 124.25
+     },
+     {
+       "id": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "label": "Cloud SQL for PostgreSQL",
+       "baseName": "Cloud SQL for PostgreSQL",
+       "group": "entity",
+       "color": "#4285F4",
+       "badge": "Entity",
+       "type": "entity",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/databases",
+         "gcp/postgresql",
+         "entity/product"
+       ],
+       "aliases": [],
+       "inDegree": 14,
+       "outDegree": 9,
+       "degree": 23,
+       "pagerank": 0.6636,
+       "isOrphan": false,
+       "excerpt": "Cloud SQL for PostgreSQL is Cloud SQL, Google Cloud's fully managed relational database service, running the PostgreSQL database engine. The service takes over database administration tasks, and applications connect with standard PostgreSQL clients.[^sql overv...",
+       "markdown": "# Cloud SQL for PostgreSQL\n\n**Cloud SQL for PostgreSQL** is Cloud SQL, Google Cloud's fully managed relational database service, running the PostgreSQL database engine. The service takes over database administration tasks, and applications connect with standard PostgreSQL clients.[^sql-overview]\n\n## Key Capabilities\n\n- **High availability**: An instance configured for high availability is a regional instance with a primary and a standby in two zones. Every write is replicated synchronously to disks in both zones before the transaction is reported as committed.[^sql-ha]\n- **IAM database authentication**: A user or service account can sign in with an IAM access token in place of a database password.[^sql-iam-auth]\n- **Authorized, encrypted connections**: The Cloud SQL Auth Proxy uses IAM permissions to decide who can connect and encrypts the connection, with no need for authorized networks or manual SSL configuration.[^sql-auth-proxy]\n- **Documented paths from both runtimes**: Cloud Run and GKE each have a supported way to connect.[^sql-connect-run][^sql-connect-gke]\n\n## Role in the Reference Architecture\n\nIn the design brief, Cloud SQL for PostgreSQL holds the `processed_events` ledger that makes the loader idempotent. The ledger has a primary key on `event_id`.[^design-brief]\n\n| Step | Loader action | Effect |\n| :--- | :--- | :--- |\n| 1 | Look up the message's `event_id` in the ledger | If present, acknowledge and stop |\n| 2 | Append the row to [BigQuery](BigQuery.md) | The event becomes queryable |\n| 3 | Insert the `event_id` into the ledger | Later redeliveries are recognized |\n| 4 | Return success to [Pub/Sub](Cloud%20PubSub.md) | The message is acknowledged |\n\nA crash between steps 2 and 3 can leave a duplicate row. The brief accepts that window and handles it with a deduplicating view. [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md) describes the general pattern.\n\nThe loader signs in with IAM database authentication, so the path from [Cloud Run](Cloud%20Run.md) to the database holds no stored password and no key file.[^design-brief] See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Operating Notes\n\n- **Respect connection limits**: Cloud SQL limits the number of concurrent connections, and every connection uses resources on both sides. Compute that scales out quickly can hit the limit, so the brief caps the loader's instance count and keeps a small pool per instance.[^sql-connections][^design-brief]\n- **Connect from GKE with a sidecar**: On [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md), the recommended setup runs the Auth Proxy as a sidecar container in the application's pod and supplies its identity through workload identity, not a key file.[^sql-connect-gke]\n- **Keep analytics elsewhere**: The ledger serves small, transactional lookups. Analytical queries over events belong in [BigQuery](BigQuery.md).\n\n## Related Notes\n\n- Pattern: [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md)\n- Concept: [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -99.59,
+       "y": -235.23,
+       "z": -41.1
+     },
+     {
+       "id": "wiki/entities/Google Kubernetes Engine.md",
+       "label": "Google Kubernetes Engine",
+       "baseName": "Google Kubernetes Engine",
+       "group": "entity",
+       "color": "#4285F4",
+       "badge": "Entity",
+       "type": "entity",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "gcp/compute",
+         "gcp/kubernetes",
+         "entity/product"
+       ],
+       "aliases": [],
+       "inDegree": 10,
+       "outDegree": 12,
+       "degree": 22,
+       "pagerank": 0.4704,
+       "isOrphan": false,
+       "excerpt": "Google Kubernetes Engine (GKE) is Google Cloud's managed Kubernetes service. Google operates the cluster control plane, and you deploy workloads through the standard Kubernetes API.[^gke overview] Aspect Autopilot Standard : : : Node management Google provisio...",
+       "markdown": "# Google Kubernetes Engine\n\n**Google Kubernetes Engine (GKE)** is Google Cloud's managed Kubernetes service. Google operates the cluster control plane, and you deploy workloads through the standard Kubernetes API.[^gke-overview]\n\n## Modes of Operation\n\n| Aspect | Autopilot | Standard |\n| :--- | :--- | :--- |\n| Node management | Google provisions, scales, and upgrades nodes | You create and manage node pools |\n| What you configure | Pod specifications and resource requests | Pods, plus node machine types and scaling |\n| Baseline configuration | Google's best practices applied by default | Chosen by the cluster operator |\n| Typical fit | Teams that want Kubernetes APIs without node operations | Workloads that need manual control of nodes |\n\nAutopilot is the recommended way to use GKE.[^gke-autopilot] The mode is covered in depth in [GKE Autopilot](../concepts/GKE%20Autopilot.md).\n\n## Key Capabilities\n\n- **Managed upgrades**: A cluster enrolls in a release channel (Rapid, Regular, Stable, or Extended) and receives Kubernetes versions at the pace that channel defines.[^gke-release-channels]\n- **Autoscaling on workload signals**: Horizontal Pod autoscaling changes the replica count in response to CPU, memory, custom metrics, or external metrics such as the backlog of a message subscription.[^gke-hpa]\n- **Keyless workload identity**: Workload Identity Federation for GKE lets IAM policies grant Kubernetes workloads access to Google Cloud APIs without service account key files. It applies the model in [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md) to pods inside a cluster.[^gke-workload-identity]\n- **Full Kubernetes surface**: Deployments, StatefulSets, Jobs, and custom resources work as they do on any Kubernetes cluster.[^gke-overview]\n\n## Role in the Reference Architecture\n\nThe design brief runs one component on GKE: the sessionizer, deployed to an Autopilot cluster.[^design-brief] Three properties moved it off [Cloud Run](Cloud%20Run.md):\n\n1. It holds open sessions in memory between messages.\n2. It keeps a long-lived streaming pull connection to [Pub/Sub](Cloud%20PubSub.md) and does not receive one HTTP request per message.\n3. It scales on subscription backlog, not on request rate.\n\nThe brief also records an open question: Cloud Run worker pools were not evaluated, and the decision should be revisited if they meet the same needs.[^design-brief] [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md) compares the two runtimes criterion by criterion.\n\n## Operating Notes\n\n- **Size from measurements**: In Autopilot mode you configure resource requests, not nodes, so requests that match real usage matter more than they do when spare node capacity hides a bad estimate.\n- **Shut down cleanly**: On a termination signal, a pull subscriber should stop receiving, finish in-flight messages, and acknowledge them. Anything left unacknowledged is delivered again. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md) and [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Reach databases without keys**: Pods connect to [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md) with their workload identity.\n- **Continue the trace**: Pull consumers read trace context from message attributes. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Related Notes\n\n- Concepts: [GKE Autopilot](../concepts/GKE%20Autopilot.md), [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md)\n- Source: [Event Analytics Design Brief Summary](../sources/Event%20Analytics%20Design%20Brief%20Summary.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -358.08,
+       "y": -258.7,
+       "z": 86.91
+     },
+     {
+       "id": "wiki/entities/index.md",
+       "label": "Entities",
+       "baseName": "index",
+       "group": "anchor",
+       "color": "#EA4335",
+       "badge": "Anchor",
+       "type": "anchor",
+       "status": "stable",
+       "updated": "",
+       "tags": [],
+       "aliases": [],
+       "inDegree": 1,
+       "outDegree": 7,
+       "degree": 8,
+       "pagerank": 0.0188,
+       "isOrphan": false,
+       "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery: Google Cloud's fully managed, serverless data platform for SQL analytics, with partitioned and clustered tables, streaming ingestion, and queryable job metadata. Cloud PubSub: Pub/Sub...",
+       "markdown": "# Entities\n\nOKF v0.3 subdirectory index for `wiki/entities/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery](BigQuery.md): Google Cloud's fully managed, serverless data platform for SQL analytics, with partitioned and clustered tables, streaming ingestion, and queryable job metadata.\n- [Cloud PubSub](Cloud%20PubSub.md): Pub/Sub, Google Cloud's asynchronous messaging service that decouples event producers from consumers through topics and push, pull, or export subscriptions.\n- [Cloud Run](Cloud%20Run.md): Google Cloud's managed platform for running containers as request-driven services and run-to-completion jobs without managing servers or clusters.\n- [Cloud SQL for PostgreSQL](Cloud%20SQL%20for%20PostgreSQL.md): Google Cloud's fully managed PostgreSQL service, used in this vault as the transactional store behind an idempotent event consumer.\n- [Google Kubernetes Engine](Google%20Kubernetes%20Engine.md): Google Cloud's managed Kubernetes service, offered in Autopilot and Standard modes, for workloads that need the full Kubernetes API.\n",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 82.47,
+       "y": 136.71,
+       "z": -128.34
+     },
+     {
+       "id": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "label": "BigQuery Governance Notes Summary",
+       "baseName": "BigQuery Governance Notes Summary",
+       "group": "source",
+       "color": "#78909C",
+       "badge": "Source",
+       "type": "source-summary",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "source/working-notes",
+         "gcp/bigquery",
+         "governance/data"
+       ],
+       "aliases": [],
+       "inDegree": 10,
+       "outDegree": 10,
+       "degree": 20,
+       "pagerank": 0.562,
+       "isOrphan": false,
+       "excerpt": "Distilled from BigQuery Governance Notes, working notes from a data platform governance review.[^governance notes] Slow dashboards and unclear access to user level columns had one root cause: a three year old unpartitioned table that every query read in full. ...",
+       "markdown": "# BigQuery Governance Notes Summary\n\nDistilled from [BigQuery Governance Notes](../../raw/bigquery-governance-notes.md), working notes from a data platform governance review.[^governance-notes]\n\n## Thesis\n\nSlow dashboards and unclear access to user-level columns had one root cause: a three-year-old unpartitioned table that every query read in full. The notes deprecate that table and set twelve rules so that its replacement stays efficient to query and simple to audit.[^governance-notes]\n\n## Key Takeaways\n\n- **Deprecate, do not patch**: The nightly-appended table is retired in favor of a day-partitioned table fed by streaming. See [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md) for the old design and [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md) for the layout that replaces it.\n- **Make the efficient query the only query**: Partitioned tables require a partition filter, so a query without one fails and scans nothing. See [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md).\n- **Verify, do not assume**: A weekly check over job metadata lists the heaviest queries against the events table. See [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md).\n- **Groups and tags, not individuals**: Access is granted to groups at dataset level, personal columns carry policy tags, and tenant-facing reports read through row-level policies.\n- **Keyless pipelines**: Writers authenticate with the identity attached to their runtime. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n\n## Rules by Theme\n\n| Theme | Rules | What they require |\n| :--- | :--- | :--- |\n| Table layout | R1 to R4 | Partition on the most-filtered date column (daily by default), cluster on up to four columns in filter order, require a partition filter, expire raw event partitions after 400 days |\n| Scan guardrails | R5 to R7 | A maximum bytes billed value on scheduled and dashboard queries, daily query quotas per project and per user, a weekly pruning check over the last 7 days of jobs |\n| Access control | R8 to R11 | Group grants at dataset level, policy tags on `user_id`, `ip_address`, and `email`, row-level policies on `tenant_id`, no service account keys |\n| Attribution | R12 | `team`, `env`, and `data_domain` labels on datasets and query jobs |\n\n## Retirement Plan for the Legacy Table\n\n1. Backfill history into the partitioned table.\n2. Repoint dashboards to a compatibility view over the new table. Every query now has to carry a date filter.\n3. Run both tables side by side for 30 days and compare daily row counts.\n4. Stop the nightly load, then delete the legacy table.\n\n## Relationship to the Design Brief\n\nThe [Event Analytics Design Brief Summary](Event%20Analytics%20Design%20Brief%20Summary.md) specifies the partitioned events table from the pipeline side: day partitions on `event_ts`, clustering by tenant and event type, and a 400-day expiry. These notes extend that specification with the rules that govern the table once it exists: who can read which columns, how scans are capped, and how pruning is verified.[^governance-notes] The two sources agree on every setting they both mention.\n\n## Open Items\n\n- Should the pruning check block a deployment, or only report?\n- Does the short-lived `sandbox` dataset need the partition filter rule?\n- Who owns the policy tag taxonomy?\n\n## Where This Source Is Used\n\n- Entity: [BigQuery](../entities/BigQuery.md)\n- Concepts: [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md), [Legacy Unpartitioned Daily Batch Table](../concepts/Legacy%20Unpartitioned%20Daily%20Batch%20Table.md), [BigQuery Partition Pruning Check](../concepts/BigQuery%20Partition%20Pruning%20Check.md)\n- Pattern: [Partition Filter Enforcement Guardrail](../patterns/Partition%20Filter%20Enforcement%20Guardrail.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -210.14,
+       "y": 240.9,
+       "z": 99.14
+     },
+     {
+       "id": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "label": "Event Analytics Design Brief Summary",
+       "baseName": "Event Analytics Design Brief Summary",
+       "group": "source",
+       "color": "#78909C",
+       "badge": "Source",
+       "type": "source-summary",
+       "status": "stable",
+       "updated": "",
+       "tags": [
+         "source/design-brief",
+         "gcp/architecture",
+         "architecture/event-driven"
+       ],
+       "aliases": [],
+       "inDegree": 19,
+       "outDegree": 17,
+       "degree": 36,
+       "pagerank": 1.0,
+       "isOrphan": false,
+       "excerpt": "Distilled from Event Analytics Platform Design Brief, a pre implementation brief written by a cloud platform team.[^design brief] Replace a nightly batch copy with a streaming path so that a product event becomes queryable within a minute, and store events in ...",
+       "markdown": "# Event Analytics Design Brief Summary\n\nDistilled from [Event Analytics Platform Design Brief](../../raw/event-analytics-design-brief.md), a pre-implementation brief written by a cloud platform team.[^design-brief]\n\n## Thesis\n\nReplace a nightly batch copy with a streaming path so that a product event becomes queryable within a minute, and store events in a layout where a query reads only the days it asks for. The brief accepts at-least-once delivery and makes it safe with an idempotency key. It does not try to guarantee exactly-once processing across every hop.[^design-brief]\n\n## Key Takeaways\n\n- **Acknowledge after durability**: The ingest API on [Cloud Run](../entities/Cloud%20Run.md) returns success only after [Pub/Sub](../entities/Cloud%20PubSub.md) has accepted the message. The no-loss goal rests on that ordering.\n- **One topic, two delivery modes**: A push subscription drives a stateless loader. A pull subscription with ordering keys feeds a stateful sessionizer. See [Event-Driven PubSub Pipelines](../concepts/Event-Driven%20PubSub%20Pipelines.md).\n- **Idempotency over exactly-once**: The loader deduplicates on `event_id` with a ledger table in [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md), and messages that keep failing move to a dead-letter topic after five attempts. See [Idempotent Event Consumer and Dead-Letter Queue](../patterns/Idempotent%20Event%20Consumer%20and%20Dead-Letter%20Queue.md).\n- **Runtime by workload shape**: Stateless, request-driven components run on Cloud Run. The stateful, backlog-scaled sessionizer runs on [GKE Autopilot](../concepts/GKE%20Autopilot.md). See [Cloud Run vs GKE Autopilot Decision Matrix](../synthesis/Cloud%20Run%20vs%20GKE%20Autopilot%20Decision%20Matrix.md).\n- **Storage that prunes**: The events table in [BigQuery](../entities/BigQuery.md) is partitioned by day, clustered by tenant and event type, and rejects queries that lack a partition filter. See [BigQuery Partitioning and Clustering](../concepts/BigQuery%20Partitioning%20and%20Clustering.md).\n- **No keys anywhere**: Every hop authenticates with an attached or federated identity. See [Workload Identity Federation](../concepts/Workload%20Identity%20Federation.md).\n- **Staged rollout**: A new revision takes 5, 25, 50, then 100 percent of traffic, and traffic returns to the previous revision if an objective is breached. See [Revision Traffic Splitting and Canary Rollback](../patterns/Revision%20Traffic%20Splitting%20and%20Canary%20Rollback.md).\n- **One trace end to end**: Trace context travels in message attributes from the HTTP request to the warehouse write. See [OpenTelemetry Trace Propagation Across Services](../patterns/OpenTelemetry%20Trace%20Propagation%20Across%20Services.md).\n\n## Component Map\n\n| Component | Runtime | Delivery | Why it runs there |\n| :--- | :--- | :--- | :--- |\n| Ingest API | [Cloud Run](../entities/Cloud%20Run.md) | HTTPS in, publish out | Stateless and bursty; scales to zero overnight |\n| Loader | [Cloud Run](../entities/Cloud%20Run.md) | Push subscription | One request per message; scales with delivery rate |\n| Sessionizer | [GKE](../entities/Google%20Kubernetes%20Engine.md) in [Autopilot](../concepts/GKE%20Autopilot.md) mode | Pull subscription with ordering keys | Holds session state in memory; scales on backlog |\n| Event store | [BigQuery](../entities/BigQuery.md) | Storage Write API appends | Day partitions, clustered by tenant and event type |\n| Deduplication ledger | [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md) | IAM-authenticated SQL connection | Primary key on `event_id` |\n\n## Targets Stated in the Brief\n\n| Goal | Target | Mechanism |\n| :--- | :--- | :--- |\n| Freshness | 95th percentile under 60 seconds from accepted request to queryable row | Streaming delivery and Storage Write API appends |\n| Durability | No loss after a success response | Publish is acknowledged before the API responds |\n| Burst tolerance | 5,000 events per second sustained, 10x bursts for up to 15 minutes | The topic buffers while consumers scale out |\n| Duplicates | At-least-once delivery, duplicates removable by `event_id` | Ledger lookup plus a deduplicating view |\n| Identity | No exported service account keys | Attached and federated identities |\n| Traceability | One trace per event | W3C trace context in message attributes |\n\n## How the Loader Stays Idempotent\n\n1. Look up the message's `event_id` in the ledger. If it is there, acknowledge and stop.\n2. Append the row to BigQuery.\n3. Insert the `event_id` into the ledger.\n4. Return a success status, which acknowledges the message.\n\nA crash between steps 2 and 3 can still leave a duplicate row. The brief accepts that window and points exact-count consumers at a view that keeps one row per `event_id`.[^design-brief]\n\n## Open Questions Carried Forward\n\n- **Connection pressure**: Scale-out of the loader multiplies PostgreSQL connections. The brief caps the instance count and keeps pools small.\n- **Hot ordering keys**: Publish throughput per ordering key is limited, so one very active session could lag. A load test is pending.\n- **Exactly-once delivery**: Would enabling it on the pull subscription remove the need for application-level deduplication in the sessionizer?\n- **BigQuery subscription**: Could a subscription that writes directly to BigQuery replace the loader for the raw table?\n- **Cloud Run worker pools**: Not evaluated. If they meet the sessionizer's state and scaling needs, the runtime decision should be revisited.\n\n## Where This Source Is Used\n\n- Entities: [Cloud Run](../entities/Cloud%20Run.md), [Google Kubernetes Engine](../entities/Google%20Kubernetes%20Engine.md), [Cloud PubSub](../entities/Cloud%20PubSub.md), [BigQuery](../entities/BigQuery.md), [Cloud SQL for PostgreSQL](../entities/Cloud%20SQL%20for%20PostgreSQL.md)\n- Synthesis: [Google Cloud Serverless Analytics Reference](../synthesis/Google%20Cloud%20Serverless%20Analytics%20Reference.md), [Production Readiness and Observability Checklist](../synthesis/Production%20Readiness%20and%20Observability%20Checklist.md)\n- Companion source: [BigQuery Governance Notes Summary](BigQuery%20Governance%20Notes%20Summary.md) sets the storage rules that this brief assumes.",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": 144.29,
+       "y": 378.85,
+       "z": 62.81
+     },
+     {
+       "id": "wiki/sources/index.md",
+       "label": "Source Summaries",
+       "baseName": "index",
+       "group": "anchor",
+       "color": "#EA4335",
+       "badge": "Anchor",
+       "type": "anchor",
+       "status": "stable",
+       "updated": "",
+       "tags": [],
+       "aliases": [],
+       "inDegree": 1,
+       "outDegree": 4,
+       "degree": 5,
+       "pagerank": 0.0188,
+       "isOrphan": false,
+       "excerpt": "OKF v0.3 subdirectory index for (see Master Index and Wiki Index). BigQuery Governance Notes Summary: Summary of data platform governance notes for BigQuery: partitioning and clustering rules, scan guardrails, access control, and the retirement of a legacy unp...",
+       "markdown": "# Source Summaries\n\nOKF v0.3 subdirectory index for `wiki/sources/` (see [Master Index](../../index.md) and [Wiki Index](../index.md)).\n\n- [BigQuery Governance Notes Summary](BigQuery%20Governance%20Notes%20Summary.md): Summary of data platform governance notes for BigQuery: partitioning and clustering rules, scan guardrails, access control, and the retirement of a legacy unpartitioned batch table.\n- [Event Analytics Design Brief Summary](Event%20Analytics%20Design%20Brief%20Summary.md): Summary of a design brief for a streaming event analytics platform: Cloud Run ingestion, Pub/Sub delivery, an idempotent loader, a stateful sessionizer on GKE Autopilot, and day-partitioned BigQuery storage.\n",
+       "sourcePlane": "local_vault",
+       "canPromoteToAce": false,
+       "ceRelPath": "",
+       "remotePublished": false,
+       "remoteConceptId": "",
+       "remoteConceptUid": "",
+       "remoteCohort": "",
+       "remoteRevision": 0,
+       "remotePublishedAt": "",
+       "products": [],
+       "layer": "L1",
+       "authorId": "",
+       "driveUrl": "",
+       "x": -114.13,
+       "y": -110.87,
+       "z": -9.67
+     }
+   ],
+   "edges": [
+     {
+       "source": "index.md",
+       "target": "purpose.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "log.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "raw/event-analytics-design-brief.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "raw/bigquery-governance-notes.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/entities/Google Kubernetes Engine.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/concepts/GKE Autopilot.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "index.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "purpose.md",
+       "target": "raw/event-analytics-design-brief.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "purpose.md",
+       "target": "raw/bigquery-governance-notes.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "purpose.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "purpose.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "purpose.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "purpose.md",
+       "target": "index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "purpose.md",
+       "target": "log.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/index.md",
+       "target": "index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/index.md",
+       "target": "wiki/concepts/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/index.md",
+       "target": "wiki/entities/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/index.md",
+       "target": "wiki/patterns/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/index.md",
+       "target": "wiki/sources/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/index.md",
+       "target": "wiki/synthesis/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "EXTENDS",
+       "color": "#00ACC1"
+     },
+     {
+       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "type": "CORROBORATES",
+       "color": "#34A853"
+     },
+     {
+       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "type": "CONTRADICTS",
+       "color": "#EA4335"
+     },
+     {
+       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "type": "EXTENDS",
+       "color": "#00ACC1"
+     },
+     {
+       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/index.md",
+       "target": "index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/index.md",
+       "target": "wiki/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/index.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/index.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/index.md",
+       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/patterns/index.md",
+       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/concepts/GKE Autopilot.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "EXTENDS",
+       "color": "#00ACC1"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/entities/Google Kubernetes Engine.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/concepts/GKE Autopilot.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/entities/Google Kubernetes Engine.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "EXTENDS",
+       "color": "#00ACC1"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/index.md",
+       "target": "index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/index.md",
+       "target": "wiki/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/index.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/index.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/synthesis/index.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "type": "CORROBORATES",
+       "color": "#34A853"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "type": "CORROBORATES",
+       "color": "#34A853"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "type": "EXTENDS",
+       "color": "#00ACC1"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "type": "SUPERSEDES",
+       "color": "#FBBC04"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/concepts/GKE Autopilot.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "target": "wiki/concepts/GKE Autopilot.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/GKE Autopilot.md",
+       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/concepts/GKE Autopilot.md",
+       "target": "wiki/entities/Google Kubernetes Engine.md",
+       "type": "EXTENDS",
+       "color": "#00ACC1"
+     },
+     {
+       "source": "wiki/concepts/GKE Autopilot.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/GKE Autopilot.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/GKE Autopilot.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/GKE Autopilot.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/GKE Autopilot.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/GKE Autopilot.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "type": "SUPERSEDES",
+       "color": "#FBBC04"
+     },
+     {
+       "source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Workload Identity Federation.md",
+       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/concepts/Workload Identity Federation.md",
+       "target": "wiki/concepts/GKE Autopilot.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/concepts/Workload Identity Federation.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Workload Identity Federation.md",
+       "target": "wiki/entities/Google Kubernetes Engine.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Workload Identity Federation.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Workload Identity Federation.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/Workload Identity Federation.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/index.md",
+       "target": "index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/index.md",
+       "target": "wiki/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/index.md",
+       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/index.md",
+       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/index.md",
+       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/index.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/index.md",
+       "target": "wiki/concepts/GKE Autopilot.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/index.md",
+       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/concepts/index.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/BigQuery.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud PubSub.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Cloud PubSub.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Cloud PubSub.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Cloud PubSub.md",
+       "target": "wiki/entities/Google Kubernetes Engine.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud PubSub.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud PubSub.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud PubSub.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud PubSub.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud PubSub.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud PubSub.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/concepts/Cloud Run Serverless Containers.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/entities/Google Kubernetes Engine.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud Run.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "target": "wiki/entities/Google Kubernetes Engine.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/concepts/GKE Autopilot.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "EXTENDS",
+       "color": "#00ACC1"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/Google Kubernetes Engine.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/index.md",
+       "target": "index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/index.md",
+       "target": "wiki/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/index.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/index.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/index.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/index.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/entities/index.md",
+       "target": "wiki/entities/Google Kubernetes Engine.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "type": "CORROBORATES",
+       "color": "#34A853"
+     },
+     {
+       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "target": "wiki/patterns/Partition Filter Enforcement Guardrail.md",
+       "type": "CORROBORATES",
+       "color": "#34A853"
+     },
+     {
+       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "type": "EXTENDS",
+       "color": "#00ACC1"
+     },
+     {
+       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "target": "raw/bigquery-governance-notes.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "target": "wiki/concepts/Legacy Unpartitioned Daily Batch Table.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "target": "wiki/concepts/BigQuery Partition Pruning Check.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/concepts/Event-Driven PubSub Pipelines.md",
+       "type": "CORROBORATES",
+       "color": "#34A853"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/patterns/Idempotent Event Consumer and Dead-Letter Queue.md",
+       "type": "CORROBORATES",
+       "color": "#34A853"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/patterns/Revision Traffic Splitting and Canary Rollback.md",
+       "type": "CORROBORATES",
+       "color": "#34A853"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "type": "COMPLEMENTS",
+       "color": "#4285F4"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "raw/event-analytics-design-brief.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/entities/Cloud Run.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/entities/Cloud PubSub.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/entities/Cloud SQL for PostgreSQL.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/concepts/GKE Autopilot.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/synthesis/Cloud Run vs GKE Autopilot Decision Matrix.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/entities/BigQuery.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/concepts/BigQuery Partitioning and Clustering.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/concepts/Workload Identity Federation.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/patterns/OpenTelemetry Trace Propagation Across Services.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/entities/Google Kubernetes Engine.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/synthesis/Google Cloud Serverless Analytics Reference.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/Event Analytics Design Brief Summary.md",
+       "target": "wiki/synthesis/Production Readiness and Observability Checklist.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/index.md",
+       "target": "index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/index.md",
+       "target": "wiki/index.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/index.md",
+       "target": "wiki/sources/BigQuery Governance Notes Summary.md",
+       "type": "LINKS_TO",
+       "color": "#94a3b8"
+     },
+     {
+       "source": "wiki/sources/index.md",
+       "target": "wiki/sources/Event Analytics Design Brief Summary.md",
        "type": "LINKS_TO",
        "color": "#94a3b8"
      }
  ⋮
```
