# ARIA ECOSYSTEM
## Intelligence without boundaries.
### Master Blueprint — v1.0

**Umbrella:** Aria Ecosystem  
**Tagline:** Intelligence without boundaries.  
**Central intelligence:** Aria  
**Command center:** Aria Nexus  
**Shared integration and coordination layer:** Aria Connect  
**Persistent memory and recovery:** OmniVault  
**Operating-system and device platform:** Janus OS, Pandora Titan and Monolith

> This document is the planning source of truth for the Aria ecosystem. It records verified repository/documentation observations separately from proposals and work that has not yet been inspected or tested.

---

## 1. Mission

Build a modular, privacy-first, provider-independent ecosystem of AI capabilities, applications, agents, devices and communities. Aria coordinates specialized capabilities; each application remains independently understandable, testable and permissioned.

The goal is broad usefulness without unrestricted access: every integration must have a clear purpose, explicit authorization, least-privilege permissions, traceable activity and a safe failure mode.

## 2. Operating principles

1. **Privacy first:** minimize collection, retain only what is needed, and make data export and deletion understandable.
2. **User authority:** require confirmation for consequential external actions, including payments, submissions, publication, deletion and sending communications.
3. **Least privilege:** separate identity, data access, tool capability and action approval.
4. **Evidence before claims:** distinguish verified facts, inference, estimates, plans, mocks and unknowns.
5. **No simulated success:** demos and mock connectors must be labeled and must never report a real-world action as completed.
6. **Provider independence:** keep memory formats, agent contracts and application interfaces portable across model providers and local models.
7. **Modularity:** applications may operate independently and integrate through documented contracts.
8. **Security by design:** protect credentials, encrypt sensitive data, log meaningful security events and test recovery.
9. **Accessibility and inclusion:** design mobile-first, accessible and multilingual experiences.
10. **Change control:** record architecture decisions, owners, commits, tests, releases and known limitations.

## 3. Ecosystem structure

### Core platform
- **Aria:** central intelligence and user-facing coordinator.
- **Aria Nexus:** command center for projects, agents, services, tasks, releases and operational health.
- **Aria Connect:** shared identity integration, consent, policy enforcement, model gateway, event/task coordination and connector directory.
- **OmniVault:** user-controlled memory, source archives, encrypted backups, synchronization, versioning and recovery.

### Existing projects to preserve and evaluate
- **Janus OS:** operating environment and device-facing platform.
- **OmniVault Android:** Android archive/memory application.
- **Janus Community:** community platform.
- **Multicolored Hat Society:** community and learning project.
- **Janus-Omega-OS:** earlier or related Janus repository; relationship to Janus-OS must be assessed before consolidation.
- **key-vault-hunter:** repository purpose and relationship to the ecosystem require code-level inspection.
- **Puzzle-:** separate puzzle investigation; keep outside the core Aria product roadmap unless explicitly integrated later.

### Proposed application families
- **Money and opportunity:** Aria MoneyFinder, Opportunity Finder, Financial Navigator, Business Builder, Marketplace and Opportunity Engine.
- **Intelligence and protection:** Aria Intelligence, Sentinel, Archive and Discovery Lab.
- **Everyday assistance:** Life Manager, Communications, Navigator, Home, Learning Lab and Health Companion.
- **Technology and creation:** Developer, Automation Studio, AI Foundry, Device Manager and Media Studio.
- **Community and devices:** Janus Community, Multicolored Hat Society, Janus OS, Pandora Titan and Monolith.

Proposed applications are roadmap items, not claims of existing implementations.

## 4. Initial repository inventory

This inventory is based on repository visibility and README/documentation inspection. It is not a full code audit or test report.

| Repository | Initial finding | Next action |
|---|---|---|
| `Wizardwalt/Janus-OS` | Janus platform; Rust runtime and web UI; Aria foundation documented under `docs/aria`. README describes provider-backed chat adapters and memory components while explicitly listing incomplete integrations and security/operations work. | Inspect branches, PRs, CI and code; preserve current work; establish architecture integration point. |
| `Wizardwalt/Janus-Omega-OS` | Related Janus repository. | Compare history, code, branches and unique assets with Janus-OS before deciding canonical status. |
| `Wizardwalt/OmniVault-Android` | Android-focused OmniVault repository. | Audit data model, encryption-at-rest, key management, backup/restore, sync and tests. |
| `Wizardwalt/janus-community` | Community website prototype per prior repository documentation review. | Inspect actual implementation, authentication, authorization, privacy and deployment readiness. |
| `Wizardwalt/multicolored-hat-society` | Community website prototype per prior repository documentation review. | Inspect actual implementation and define its distinct role and shared services. |
| `Wizardwalt/key-vault-hunter` | Purpose not yet established. | Inspect repository structure, README, dependencies and security implications. |
| `Wizardwalt/Puzzle-` | Separate puzzle investigation. | Keep isolated; do not mix puzzle secrets, compute workflows or data with Aria platform. |

**External project to re-establish:** Aria MoneyFinder was previously recorded as a Replit app with ID `64396e2c-6e8d-44cd-a81f-44bccbb98504` and URL https://replit.com/replid/64396e2c-6e8d-44cd-a81f-44bccbb98504. Current connector lookup did not find it. Its ownership/access and current implementation must be revalidated before further edits. Earlier Replit update requests were accepted for processing, but no verified test report was obtained.

## 5. Build order and exit criteria

### Phase 0 — Inventory and baseline (current)
1. Confirm all repositories and external app access.
2. Record default branches, active branches, open PRs, latest commits and CI status.
3. Inspect project structure, build instructions, dependencies and secrets handling.
4. Run or retrieve reproducible baseline checks where the environment permits.
5. Record what is implemented, partially implemented, mocked, planned or unknown.
6. Map shared capabilities and duplicate functionality.
7. Identify security and data-loss risks before integration.

**Exit:** a reviewed inventory with repository links, commit SHAs, CI evidence, risks and next actions.

### Phase 1 — Architecture and governance
1. Define system boundaries and trust zones.
2. Define identity, organization and user ownership.
3. Define permission scopes and approval levels.
4. Define portable agent, tool, memory and connector contracts.
5. Define audit events, retention and data lifecycle.
6. Define threat model, incident response and recovery.
7. Record architecture decisions and version compatibility.

**Exit:** approved architecture, threat model and interface contracts.

### Phase 2 — Aria Nexus
1. Project and repository dashboard.
2. Task, milestone and dependency tracking.
3. Agent registry and execution history.
4. Connector and service health.
5. Build, test, release and incident status.
6. Decision log and documentation index.
7. User approval queue and emergency stop.

**Exit:** Nexus displays evidence-backed status and does not confuse planned work with completed work.

### Phase 3 — Aria Connect
1. Shared authentication integration (not a new identity provider unless required).
2. Consent and least-privilege policy enforcement.
3. Provider-independent model gateway.
4. Agent and task orchestration.
5. Connector registry and secret isolation.
6. Event and notification routing.
7. Immutable or tamper-evident action audit where feasible.
8. Contract and integration tests.

**Exit:** two independent applications can communicate through scoped, tested contracts with user-controlled authorization.

### Phase 4 — OmniVault integration
1. Audit encryption at rest and key lifecycle.
2. Define canonical portable memory/archive formats.
3. Add scoped read-only integration first.
4. Add import/export, versioning and recovery verification.
5. Add sync conflict handling and offline behavior.
6. Test restore on a clean device/environment.
7. Document retention and deletion guarantees.

**Exit:** verified encrypted storage and tested backup/restore, with explicit access boundaries.

### Phase 5 — Stabilize first applications
1. Re-establish MoneyFinder access and inspect current code.
2. Complete MoneyFinder implementation and connector truthfulness.
3. Build the complete production artifact.
4. Run unit, integration, accessibility, security and end-to-end checks.
5. Fix defects and repeat the production build and tests.
6. Publish only after release criteria pass.
7. Perform equivalent evidence-based audits before releasing other applications.

**Exit:** release report includes exact commit, build command/result, test names/results, unresolved defects and real-versus-mock connector inventory.

### Phase 6 — Expand application suites
Build in dependency order: Intelligence/Sentinel/Archive/Discovery; Opportunity and Business; Everyday tools; Developer/Automation/AI Foundry/Media; then community and device integrations.

Each application must have a product brief, data classification, permission model, threat assessment, test plan, operational owner and release criteria before implementation.

### Phase 7 — Ecosystem release and operations
1. Cross-application authorization and isolation tests.
2. Failure, offline and recovery drills.
3. Security review and dependency scanning.
4. Accessibility and mobile testing.
5. Production builds and post-build regression tests.
6. Monitoring, incident response and rollback.
7. Public capability matrix and known-limitations report.

**Exit:** a versioned ecosystem release with reproducible evidence and documented operational ownership.

## 6. Required status vocabulary

Every feature and project must use one of these states:
- **Proposed:** idea only.
- **Specified:** requirements documented.
- **In progress:** implementation underway.
- **Implemented:** code exists; not necessarily tested.
- **Tested:** named tests passed at a recorded commit.
- **Released:** deployed or distributed with release evidence.
- **Limited:** works only under documented constraints.
- **Mock/demo:** simulated behavior, not a real integration.
- **Blocked:** a named dependency or access issue prevents progress.
- **Retired:** intentionally discontinued with rationale.

Never promote a status without evidence.

## 7. Immediate action register

| ID | Action | Priority | Status |
|---|---|---:|---|
| AEC-001 | Inspect Janus-OS branches, PRs and latest CI evidence | Critical | In progress; PR #74 exact-head checks recorded below |
| AEC-002 | Compare Janus-OS and Janus-Omega-OS | High | Not started |
| AEC-003 | Audit OmniVault encryption, keys and recovery | Critical | In progress; preservation hardening and scoped sharing PRs open; full audit pending |
| AEC-004 | Inspect community projects and security posture | High | In progress; privacy, OIDC and CORS changes open; hosted backend verification blocked |
| AEC-005 | Identify key-vault-hunter purpose and risks | Medium | Not started |
| AEC-006 | Re-establish MoneyFinder Replit access | Critical | Blocked pending lookup |
| AEC-007 | Draft Aria Nexus product and architecture specification | High | In progress; live app exists, product/spec audit incomplete |
| AEC-008 | Define Aria Connect interfaces and authorization model | High | In progress; integration hub is not yet proof of a shared backend |
| AEC-009 | Create central decision, risk and test evidence registers | High | In progress; this blueprint is the initial register, coverage incomplete |

## 8. Definition of done

A project is not complete because a prompt was submitted, a prototype renders, or documentation says a feature exists. Completion requires:
- Code at a known commit.
- Reproducible build instructions and a successful build.
- Relevant automated and manual tests with recorded results.
- Security and privacy checks appropriate to its data and capabilities.
- Real integrations distinguished from placeholders and manual handoffs.
- Known limitations and external dependencies documented.
- Release evidence and rollback/recovery plan.

---

**ARIA ECOSYSTEM — Intelligence without boundaries.**


## 9. Operational evidence snapshot — 2026-12-01

This is a point-in-time evidence record, not a declaration that the ecosystem is complete. PRs remain drafts until their own acceptance criteria pass.

### Live application and deployment

- **Aria Nexus** — AppDeploy app ID `aria-nexus-ei60dk`; live URL https://aria-nexus-ei60dk.v2.appdeploy.ai/. Latest inspected deployment state: `ready`. QA snapshot reported zero frontend, backend and network errors. The source snapshot version was `1796137056147`; latest app-change timestamp was `2026-12-01T14:57:36.245Z`.
- The inspected traffic records for Nov 29 and Nov 30 showed zero views. This is not a functional defect verdict, but it means adoption/usage has not been demonstrated by those records.
- The Integration Hub contains a provider/service catalog and local browser storage for status records. A user-selected “Connected” status is not proof of authentication or a live API connection. No live provider connection health was verified in this audit.
- The AppDeploy account inspection exposed Aria Nexus only. This is not evidence that other projects do not exist or are offline.

### Repository and pull-request evidence

| Workstream | Evidence at this snapshot | What remains unproven |
|---|---|---|
| Janus OS / Aria runtime | PR #74: https://github.com/Wizardwalt/Janus-OS/pull/74. Head used for the Dec 1 exact-head runs: `e2d2c3e2905eedb61bec70ae269596b5ebb5d80c`. JanusOS CI run `46179315346`, APK run `46179315102`, runtime integration run `46179315089`, and retry/idempotency run `46179315101` passed. | Emulator smoke run `46179315162` failed: APK installed and process/resumed activity were present, but the expected UI hierarchy was not captured. Diagnostics artifact: https://github.com/Wizardwalt/Janus-OS/actions/runs/46179315162/artifacts/15277297340. No Janus fatal exception was identified in the inspected logs; an unrelated Android phone-service startup ANR and emulator contention were observed. Root cause remains unresolved. |
| Janus cross-project verification | The same PR's cross-project Android/backend jobs stopped at the explicit least-privilege secret preflight. | Configure `CROSS_PROJECT_READ_TOKEN` directly in Janus-OS GitHub Actions secrets. It must be a fine-grained token with Contents: Read on OmniVault-Android, janus-community and multicolored-hat-society. Never paste the token into chat. |
| OmniVault Android | PR #27: https://github.com/Wizardwalt/OmniVault-Android/pull/27 adds original-preservation and symlink-safe restore checks. PR #28 adds consent-scoped encrypted conversation sharing, temporary read-only URI access, expiry/revocation and metadata-only audit. | PR #27 run `46178291367` failed before any job step was recorded; this is an Actions runner/log availability failure, not a source-test result. PR #28 exact-head unit/build/instrumentation and physical-device round-trip remain outstanding. |
| Janus Community | PR #26 adds private-by-default profiles and provider-neutral OIDC identity mapping; PR #27 adds strict exact-origin CORS. | Backend/static hosted runs were reported as failing before runner steps/logs. No hosted Rust/PostgreSQL test result is established. The OIDC module explicitly expects a separate upstream verifier; it does not implement token signature/issuer/audience/expiry/nonce verification or production account recovery. |
| Multicolored Hat Society | PR #26 hardens exact lab-target syntax and rejects ambiguous numeric host forms; PR #27 adds a read-only public feed with safe text rendering and exact-origin CORS. PR #27's Node syntax/regression checks were reported passing locally. | Rust hosted CI and PostgreSQL-backed verification remain pending because current Actions attempts did not reach executed steps. Lab target validation does not resolve DNS, prove ownership or authorize execution. |
| Aria Prompt Forge | Identified in prior project planning as a distinct ecosystem workstream. | No confirmed canonical repository or current exact-head evidence is included in this snapshot. Locate and reconcile before declaring status. |
| Janus-Omega-OS | Repository exists separately from Janus-OS. | Compare histories, unique assets and current purpose before any consolidation or retirement decision. |
| key-vault-hunter and Puzzle- | Separate repositories were discovered. Puzzle work remains a separate investigation. | Inspect key-vault-hunter purpose and dependencies. Keep puzzle secrets, compute and workflows outside the core Aria product boundary. |

### Full ecosystem workstream register

The ecosystem scope is larger than the currently verified repository set. The following are tracked as first-class workstreams whether or not a dedicated repository has yet been confirmed:

- **Aria Core:** central intelligence, user context, policy, model selection, memory retrieval and action approvals.
- **Aria Nexus:** command center, project/repository inventory, task orchestration, connector catalog, health evidence, audit trail and approval queue.
- **Aria Connect:** shared provider-neutral integration contracts, scoped identity, consent, connector execution, secrets isolation, events and cross-app authorization.
- **Aria Prompt Forge:** prompt engineering lifecycle, reusable prompt library, evaluation, versioning, testing and safe execution profiles.
- **OmniVault:** immutable source archives, encrypted durable memory, import/export, derived memory, versioning, sync, offline operation, backup and verified recovery.
- **Janus OS / Janus Omega OS:** mobile/desktop operating environment, Android runtime, device services, provider-backed applications and secure app integration.
- **Janus Community:** privacy-first community identity, profiles, discussions, moderation, reporting and account recovery.
- **Multicolored Hat Society:** six-track learning/community environment, public discussion feed, finite authorized lab scopes and safe human review.
- **MoneyFinder and opportunity/business applications:** financial/opportunity discovery, marketplace and business-building concepts. MoneyFinder access is still a blocker pending verified connector lookup.
- **Intelligence and protection applications:** Intelligence, Sentinel, Archive and Discovery Lab concepts.
- **Everyday assistance:** Life Manager, Communications, Navigator, Home, Learning Lab and Health Companion concepts.
- **Technology and creation:** Developer, Automation Studio, AI Foundry, Device Manager and Media Studio concepts.
- **Pandora Titan / Pip-Boy:** wearable universal survival machine, one-handed coordination interface, communications, power and field utility. This is a hardware/product design workstream, not a verified physical prototype.
- **Monolith:** rack-mounted charging system and larger companion AI computer. Hardware, power, thermal, network and enclosure validation remain future engineering work.
- **Aria mascot and shared visual identity:** consistent humanlike android/mascot direction across Janus and OmniVault; visual assets and production use require their own source-of-truth inventory.
- **Puzzle investigations:** maintained independently from core ecosystem delivery; no puzzle key or solution should be implied without cryptographic verification.

### Daily execution rule

Each daily cycle must: (1) refresh repository and external-app inventory; (2) inspect current branch heads and PRs; (3) run or retrieve tests where authorized and technically possible; (4) fix one or more verified defects on isolated branches when safe; (5) record exact commit, CI run and deployment evidence; (6) update dependencies, risks and blockers; and (7) continue with an independent workstream when a runner, credential or external-access blocker prevents progress elsewhere. A scheduled report alone is not implementation work. No background run is considered complete until its run history records completion.

### Immediate next sequence

1. Diagnose Janus emulator rendering separately from app correctness; rerun on a less constrained emulator configuration before changing application UI based only on a runner failure.
2. Add the read-only cross-project token in GitHub, then rerun the pinned OmniVault, Community and Society checks.
3. Re-run OmniVault exact-head Android tests once Actions runners are available; complete the real-device consent/expiry/revocation/round-trip checklist.
4. Reconcile Prompt Forge and Aria Core repository identity and implementation status.
5. Compare Janus-OS with Janus-Omega-OS and inspect key-vault-hunter without merging or deleting anything.
6. Expand Nexus from a local status catalog into evidence-backed, authenticated integration health and project/task control.
7. Maintain a separate hardware engineering register for Pandora Titan, Pip-Boy and Monolith, including requirements, bill of materials, safety, power, thermal and prototype acceptance.


### Prompt Forge verification detail

The private repository `AriaEcosystems/aria-` was independently located and inspected. Its README identifies it as **Aria Prompt Forge**, and its current scope combines the provider-independent prompt engineering platform with the initial Aria Nexus local-first control center and multi-AI investigation network. The repository is not the same thing as the separately deployed AppDeploy Aria Nexus app; keep those artifacts and release states distinct until their relationship is explicitly reconciled.

PR #1, `feat/core-foundation`, is open and draft. The PR's current recorded head is `cdd681f4868e0dc9b78871dbff6ed7916c6e6ef8`. The exact-head workflow lookup returned three completed successful runs: Core CI `46636151010`, Web client CI `46636151028`, and Android client CI `46636151061`. The PR reports 76 passing Python tests plus Ruff, a passing TypeScript check and Vite production build, and a successful Android debug build/artifact upload. These are CI results, not a production deployment or a physical-device acceptance report.

The README and architecture document describe a local-only, single-operator Nexus prototype: localhost binding, strong bearer token, in-memory mission history, explicit plaintext OmniVault export, and no privileged tool execution. The multi-AI package currently supports six configured backends (OpenAI, Anthropic, Gemini, DeepSeek, xAI and Ollama), text-only requests, explicit model IDs and per-model cloud pricing, and an in-process estimated per-mission budget. The budget is not a provider-enforced billing cap. Live provider requests require credentials and explicit model/pricing configuration; no authenticated live request was executed in this audit. The implementation PR itself documents major remaining production gates, including cloud sync/conflict resolution, encrypted backup/restore, identity onboarding, tenant-scoped provider credential storage, durable jobs/cancellation, rate limiting, streaming/multimodal/tool execution, key rotation and security testing.
