# Distributed Log Monitoring & Time-Series Analytics Pipeline

A low-overhead, end-to-end telemetry and distributed systems pipeline built entirely from scratch in **Rust** and **WebAssembly**. This project demonstrates a production-grade approach to harvesting local operating system metrics, streaming raw telemetry frames across network boundaries, maintaining thread-safe asynchronous state, and reactively rendering data on a web interface.

---

## 🏗️ Architectural Framework: Rule, Engine, System

The application is structured into three highly decoupled core tiers to ensure strict separation of concerns, scalability, and memory efficiency:

+---------------------------------------+
|            THE SYSTEM                 |  ---> Polls OS counters & hardware metrics
|     (Native Background Agent)         |       Streams metrics every 5 seconds
+---------------------------------------+
|  [JSON Payload over HTTP]
v
+---------------------------------------+
|            THE ENGINE                 |  ---> Asynchronous multi-threaded router (Axum)
|         (Backend Server)              |       Thread-safe shared state management
+---------------------------------------+
|  [REST API / CORS Handshake]
v
+---------------------------------------+
|             THE RULE                  |  ---> Client-side dashboard (Leptos)
|          (Frontend WASM)              |       Compiled to WebAssembly for native speed
+---------------------------------------+

1. **The System (Native Background Agent):** A low-overhead utility designed to sample system metrics directly from the host operating system, serialize the telemetry frames, and pipe them across the network via non-blocking HTTP requests.
2. **The Engine (Backend Router):** A high-performance asynchronous server built on **Axum** and **Tokio**. It exposes dynamic ingress endpoints, manages thread-safe concurrent state using atomic reference counters and mutexes (`Arc<Mutex<T>>`), and acts as the central data broker.
3. **The Rule (Frontend UI):** A client-side web application built using **Leptos**. Instead of traditional JavaScript frameworks, it compiles down into raw **WebAssembly (WASM)**, providing a high-performance web runtime environment that renders incoming metric matrices reactively.

---

## 🛠️ Core Engineering & System Design Highlights

* **Asynchronous Multi-Threaded State Management:** Implemented thread-safe, concurrent state tracking on the backend utilizing `Arc<Mutex<V>>` layers to safely coordinate atomic updates across processing threads during simultaneous read/write cycles.
* **Hardware Telemetry Extraction:** Built a dedicated subsystem inside the background agent capable of directly querying physical system tables and state metrics, removing dependency on bulky third-party abstraction layers.
* **WebAssembly (WASM) Compilation Target:** Structured the client frontend to target `wasm32-unknown-unknown`, shifting data evaluation and interface drawing cycles entirely into native browser execution environments.
* **Network-Level Security & Handshaking:** Configured middleware orchestration layers via `tower-http` to address Cross-Origin Resource Sharing (CORS) rules, allowing multi-origin clients to smoothly negotiate data pipelines without browser security blockades.

---

## 💾 Project Topology

This repository is maintained as a unified cargo workspace containing four highly specialized packages:

* `/agent`: The background system sampler. Handles target OS hardware hooks.
* `/backend`: The asynchronous engine. Governs storage state, Axum routing, and CORS policy middleware.
* `/frontend`: The WASM user dashboard. Evaluates and displays live pipeline streams.
* `/shared`: Common data contract types and serialization protocols utilized across all packages to guarantee contract safety.

---

## 🚀 Local Deployment Setup

To execute the full distributed topology on your local system, spin up the individual components across three separate terminal windows:

### Prerequisites
Ensure your local Rust toolchain contains the WebAssembly targets and development tools:
```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

### 1. Launch the Engine (Backend)
```bash
cd backend
cargo run
```
Server boots online at `http://localhost:4000`

### 2. Launch the Frontend
```bash
cd frontend
trunk serve
```
Trunk asset pipeline compiles and exposes the browser interface at `http://localhost:8080`

### 3. Launch the Agent
```bash
cd agent
cargo run
```
Begins actively tracking hardware parameters and executing network payload transfers every 5 seconds.

---