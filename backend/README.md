# Multi-Tenant SaaS ERP Backend

Rust microservices workspace for the ERP platform.

## Structure

```
backend/
├── shared/           # Shared library (db, cache, auth, models)
├── services/
│   ├── gateway/      # API Gateway
│   ├── auth/         # Authentication service
│   ├── school/       # School entity management
│   ├── office/       # Office entity management
│   ├── lms/          # Library Management System
│   └── ai/           # HeatWave GenAI integration
├── plugins/
│   ├── attendance/   # Attendance tracking (NoSQL)
│   ├── finance/      # Fee management
│   ├── payroll/      # Salary processing
│   ├── exams/        # Exam management
│   ├── id-card/      # ID card generation
│   └── billing/      # Platform billing
├── Cargo.toml        # Workspace definition
├── Containerfile     # Podman build spec
└── .env.example      # Environment template
```

## Quick Start

```bash
# Copy environment file
cp .env.example .env

# Edit .env with your database credentials

# Build all services
cargo build --release

# Run a specific service
cargo run -p auth-service
```

## Services

| Service | Port | Description |
|---------|------|-------------|
| gateway | 8080 | API Gateway, JWT validation |
| auth-service | 8081 | Login, signup, tokens |
| school-service | 8082 | Students, classes, teachers |
| office-service | 8083 | Employees, departments |
| lms-service | 8084 | Books, loans, members |
| ai-service | 8085 | HeatWave GenAI |
| attendance-plugin | 8086 | Attendance tracking |
| finance-plugin | 8087 | Fee management |
| payroll-plugin | 8088 | Salary processing |
| exams-plugin | 8089 | Exam management |
| id-card-plugin | 8090 | ID card generation |
| billing-plugin | 8091 | Platform billing |

## Podman Build

```bash
# Build with Podman
podman build -t erp-backend -f Containerfile .

# Run auth service
podman run -p 8081:8080 erp-backend ./auth-service

# Run gateway
podman run -p 8080:8080 erp-backend ./gateway

# Run with environment file
podman run --env-file .env -p 8081:8080 erp-backend ./auth-service
```

## Testing

```bash
# Run all tests
cargo test

# Run tests for specific service
cargo test -p auth-service
```
