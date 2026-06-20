# Identity Trust Framework

Rust prototype for a privacy-first, risk-based identity trust framework for the IIT Gandhinagar cybersecurity hackathon.

The demo keeps the enterprise architecture shape while staying runnable on one laptop: multi-channel events enter an Axum gateway, a pure Rust risk engine creates explainable scores, the gateway returns the decision in real time, and a live dashboard streams the SOC view over WebSockets.

## What It Covers

- Account takeover signals: new device, behavioral deviation, impossible travel.
- KYC and recovery risk: account recovery after repeated failed logins.
- Insider misuse: privileged actions after failed authentication and off-hours privileged access.
- Friction optimization: low-risk sessions silently pass, medium-risk sessions receive step-up auth, and critical events route to SOC alert.
- Privacy-first posture: the browser extension collects behavioral features, not raw keystrokes or page contents.

## Run

```powershell
cargo run -p gateway
```

Open [http://127.0.0.1:8080](http://127.0.0.1:8080).

In another terminal, generate multi-channel traffic:

```powershell
cargo run -p simulator
```

The dashboard also has two built-in demo buttons:

- `Send normal event`: baseline web/mobile login behavior.
- `Trigger high risk`: privileged internal action after repeated failed logins, producing a SOC alert.

## Architecture

```mermaid
flowchart LR
  Web[Browser extension / Web SDK] --> Gateway[Axum edge gateway]
  Mobile[Mobile SDK simulation] --> Gateway
  API[API / B2B channel simulation] --> Gateway
  Branch[Branch / ATM simulation] --> Gateway
  Internal[Staff portal simulation] --> Gateway

  Gateway --> Engine[Risk engine crate]
  Engine --> Baseline[In-memory per-user baseline]
  Engine --> Policy[Decision policy]
  Policy --> Pass[Silent pass]
  Policy --> StepUp[Soft challenge]
  Policy --> Block[Hard block]
  Policy --> SOC[SOC alert]
  Gateway --> WS[WebSocket stream]
  WS --> Dashboard[Live trust console]
```

## Workspace

```text
crates/common        Shared event, risk, and dashboard contracts
crates/risk-engine   Explainable baseline, rules, aggregation, and policy mapping
crates/gateway       Axum HTTP/WebSocket gateway and static dashboard host
crates/simulator     Synthetic multi-channel event generator
dashboard/           SOC-style live browser dashboard
extension/           Manifest V3 web-channel signal collector
```

## Production Expansion Path

This prototype can be expanded into the enterprise architecture from the design notes by replacing direct in-process scoring with Kafka or Redpanda topics, moving the baseline into Redis/Postgres feature stores, adding dedicated enrichment workers, serving heavy ML/KYC models through ONNX or Python gRPC services, and externalizing policy through Rego/OPA.

## Quality Gates

Run these before pushing:

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Submission Help

Use [docs/SUBMISSION.md](docs/SUBMISSION.md) for the form fields and [docs/DEMO.md](docs/DEMO.md) for demo instructions.

## Deploy On Render

This repo includes `render.yaml`. Connect the GitHub repo to Render and create a Blueprint or a Web Service. The gateway binds to `0.0.0.0:$PORT` in production and serves both the API and dashboard.
