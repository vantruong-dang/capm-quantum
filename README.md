# CAPM Quantum: Correlation-Aware Programming Model

> A topological quantum computing framework with formal stability guarantees

## 🎯 Features

- **High-performance Rust engine** (50x faster than Python/NetworkX)
- **Formal stability analysis** with three-pillar operational criteria
- **Deterministic search algorithms** (>99% success probability)
- **Noise-resilient architecture** via topological damping
- **Schur complement implementation** for true model validation

## 🛠 Technical Specifications

- **Language:** Rust 2021 Edition
- **Compiler:** `rustc 1.70.0+`
- **Key Dependencies:**
  - `sprs`: Sparse matrix operations
  - `faer`: High-performance linear algebra
  - `rayon`: Parallel computing
  - `ndarray`: N-dimensional arrays

## 🔬 Scientific Reproducibility

All simulations follow strict reproducibility protocols:

- **Deterministic builds** via `Cargo.lock` (committed for exact reproducibility)
- **Fixed random seeds** using `rand_chacha`
- **Version-controlled environment** (Rust 2021 Edition)
- **CSV data pipeline** with exact seed documentation
- **CI/CD pipeline** for automated testing and validation

> "All simulations and analyses were performed using a deterministic computational environment based on the Rust 2021 Edition toolchain to ensure exact reproducibility of results."

## 📁 Project Structure

```
capm-quantum/
├── src/                    # Source code
│   ├── core/              # Core traits (Hamiltonian, Integrator, Simulator)
│   ├── models/            # Model implementations (ToyModel, GraphModel)
│   └── stability/         # Three-pillar stability protocol
│       ├── spectral.rs    # Pillar 2: Spectral gap calculations
│       ├── scf.rs         # Pillar 1: Self-consistent field iteration
│       ├── dynamical.rs   # Pillar 3: Time evolution and leakage
│       └── protocol.rs    # Algorithm 1: Critical coupling detection
│
├── tests/                  # TDD test suite (8 test files, 18 tests)
│   ├── spectral_tests.rs
│   ├── scf_tests.rs
│   ├── dynamical_tests.rs
│   ├── protocol_tests.rs
│   ├── algorithm_1.rs
│   ├── algorithm_2.rs
│   ├── three_pillars.rs
│   └── invariants.rs
│
├── docs/                   # Methodology documentation
│   ├── stability_criteria_v1.1.md
│   ├── scaling_note_v1.0.md
│   └── architecture_design.md
│
├── examples/               # Usage examples
│   ├── basic_usage.rs
│   └── stability_demo.rs
│
└── scripts/                # Utility scripts
    └── run_tests.sh
```

## 🧪 Testing Philosophy

We follow **Test-Driven Development (TDD)** with three test layers:

1. **Unit Tests**: Test individual components in isolation
2. **Integration Tests**: Test interactions between components
3. **Property Tests**: Verify mathematical invariants

## 🚀 Getting Started

```bash
# Clone repository
git clone https://github.com/vantruong-dang/capm-quantum.git
cd capm-quantum

# Run all tests
cargo test

# Run specific test suite
cargo test --test spectral_tests

# Build for release
cargo build --release
```

## 📚 Documentation

- [Operational Stability Criteria v1.1](docs/stability_criteria_v1.1.md)
- [Scaling Theory Formalization](docs/scaling_note_v1.0.md)
- [Architecture Design](docs/architecture_design.md)
- [SIIP Specification](docs/specs/SIIP/SIIP.md) – Reference specification for epistemic admissibility

For an overview of the repository scope and positioning, see [RESEARCH_POSITIONING.md](RESEARCH_POSITIONING.md).

## 📄 License

MIT License - see [LICENSE](LICENSE) file for details.
