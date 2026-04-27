# Kiwi 🥝

A full-stack setup pairing a blazing-fast Rust API with a sleek Next.js frontend, backed by an Etcd database.

## 🛠 Tech Stack

### Backend
- **Rust & Axum**: Extremely fast, ergonomic async web framework.
- **Etcd**: Distributed, reliable key-value store for native persistence.
- **Utoipa**: Automatic OpenAPI (Swagger) generation.
- **Tower-HTTP**: Built-in CORS and middleware management.

### Frontend
- **Next.js & React**: Modern app router for fast server-side rendering.
- **Vanilla CSS**: Premium, custom glassmorphic UI avoiding bulky utility frameworks.

### Infrastructure & Testing
- **Docker Compose**: Single-command orchestration for API, Database, and Frontend.
- **K6**: Built-in load testing script to validate backend resilience.

---

## 🚀 Getting Started

### Prerequisites
- [Docker](https://docs.docker.com/get-docker/) & Docker Compose
- (Optional) [Rust](https://rustup.rs/) & Make for local development.

### Running the Stack
Launch the entire stack (API, Etcd, Frontend) with a single command:
```bash
docker compose up -d --build
```

### Accessing the Services
- **Web Dashboard**: [http://localhost:3000](http://localhost:3000)
- **API Swagger Docs**: [http://localhost:8000/docs](http://localhost:8000/docs)
- **Etcd Instance**: `localhost:2379`

---

## 🧪 Testing & Validation

### Integration Testing
With the stack running (`docker compose up -d`), run the Rust integration tests against the live Etcd database:
```bash
make test
```

### Stress Testing (K6)
Test the limits of the Axum framework and Etcd using our built-in load testing script. This command spins up a temporary `grafana/k6` container, executes `stress_test.js`, and prints out a detailed performance report.
```bash
make stress
```

---

## 🤝 Contributing
Please see [CONTRIBUTING.md](CONTRIBUTING.md) for details on how to get started, make changes, and open pull requests.
