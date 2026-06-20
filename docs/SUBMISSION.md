# Hackathon Submission Notes

## Understanding of Problem

Banks need to continuously validate whether a customer or enterprise user session is trustworthy without forcing verification at every step. The system must detect risky context changes such as new devices, behavioral anomalies, suspicious recovery attempts, KYC fraud signals, and privileged-access misuse, then trigger extra verification only when the live risk score is elevated.

## Risks Addressed

- Account Takeover (ATO)
- KYC Fraud
- Insider Threats
- Suspicious Account Recovery
- Privileged Access Misuse
- New Device Risk
- Behavioral Anomalies

## Proposed Solution

A Rust-based Identity Trust Framework with a lightweight multi-channel event gateway, an explainable risk engine, adaptive decisions, a live SOC dashboard, a browser-extension web collector, and a simulator for mobile/API/branch/internal channels. Each event receives a real-time trust score with reason codes. Low-risk activity silently passes, medium-risk activity triggers step-up verification, and critical privileged misuse routes to SOC alert.

## File Architecture / Workflow Diagram

Use `docs/architecture-workflow.mmd` for the upload field if Mermaid is accepted. If the form requires an image, render it to PNG or PDF first.

```mermaid
flowchart LR
  Web[Browser extension / Web SDK] --> Gateway[Axum edge gateway]
  Mobile[Mobile SDK simulation] --> Gateway
  API[API / B2B simulation] --> Gateway
  Branch[Branch / ATM simulation] --> Gateway
  Internal[Staff portal simulation] --> Gateway
  Gateway --> Engine[Explainable Rust risk engine]
  Engine --> Rules[Rules: new device, geo jump, recovery risk, behavioral deviation, privileged misuse]
  Engine --> Baseline[Per-user behavioral baseline]
  Rules --> Decision[Risk score + decision]
  Baseline --> Decision
  Decision --> Low[Silent pass]
  Decision --> Medium[Soft challenge]
  Decision --> High[Hard block]
  Decision --> Critical[SOC alert]
  Gateway --> Stream[WebSocket live feed]
  Stream --> Dashboard[SOC dashboard]
```

## Technology Stack

- Rust 2024 workspace
- Axum + Tokio for HTTP/WebSocket gateway
- Serde/JSON shared event contracts
- DashMap in-memory per-user baseline store
- Explainable statistical risk scoring with EWMA/z-score style baselines
- Static HTML/CSS/JavaScript live dashboard
- Chrome Manifest V3 browser extension collector
- Reqwest-based multi-channel traffic simulator
- Mermaid for workflow architecture

## Demo / Prototype Link

Best submission: a live dashboard URL deployed on Render, Railway, Fly.io, or a university-hosted VM.

Acceptable backup: GitHub repository link with README run instructions.

Avoid submitting only a binary. A binary is hard for judges to trust, inspect, and run across operating systems. Use a hosted web demo as the primary link and keep compiled binaries only as release artifacts if needed.

Suggested placeholder before deployment:

```text
https://github.com/<your-username>/<repo-name>
```

Suggested final after deployment:

```text
https://<identity-trust-demo>.onrender.com
```
