# ADR-001: Desktop framework

Status: Proposed; pending architecture approval and platform validation.

## Context

Ybud needs a local-first desktop UI on macOS, including Apple Silicon, and
Windows 11. It must not require a cloud service or mandatory account.

## Decision

Propose Tauri 2 with React and TypeScript for the interface and Rust for domain
services. Keep the webview presentation separate from financial calculations and
restrict IPC capabilities and navigation. Use native dialogs for approved file
access. Evaluate shadcn/ui, Tailwind, Zustand and Recharts for accessibility,
licensing and compatibility before pinning versions.

## Alternatives and consequences

Electron provides a larger web ecosystem but bundles a browser runtime. Fully
native UIs could provide closer platform integration but require multiple UI
implementations. Tauri offers a shared UI and Rust backend but introduces native
toolchain, platform webview, signing and packaging dependencies. These tradeoffs
are hypotheses until verified on the actual targets; no size or security
advantage is assumed.

## Validation and release gate

With official documentation and target machines, verify supported OS and
architecture versions, toolchain and webview prerequisites, frontend and plugin
compatibility, Apple Silicon native builds, installer formats, certificates,
macOS signing/notarization, Windows signing, update policy and offline launch.
Record exact versions and evidence during implementation. References:
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/),
[distribution](https://v2.tauri.app/distribute/) and
[security capabilities](https://v2.tauri.app/security/capabilities/).
Direct access was blocked during Phase 1; current compatibility and the linked
content have not been verified.
