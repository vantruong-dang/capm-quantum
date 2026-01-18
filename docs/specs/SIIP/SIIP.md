# SCF Initialization Invariance Protocol (SIIP)

**Protocol Name:** SCF Initialization Invariance Protocol (SIIP)
**Version:** 1.2.1 (Final Freeze)
**Status:** ACTIVE (Stable Specification)
**Date:** 2026-01-19
**Epistemic Classification:** Normative Framework for Solver Claim Admissibility
**RFC Compliance:** 2119

## Normative Language
The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be interpreted as described in RFC 2119.

This document defines normative requirements. All examples and physical contexts are informative and provided in annex documents.

## 1. Objective and Epistemic Ceiling

### 1.1 Primary Objective
To establish **epistemic admissibility criteria** for self-consistent field (SCF) solvers. A SIIP-compliant solver is **permitted** to admit physical interpretation of its fixed points; a non-compliant solver is **explicitly barred** from such interpretation within the SIIP epistemic framework.

### 1.2 What SIIP Does (Epistemic Boundary)
- Certifies **internal consistency and mathematical stability**
- Provides **diagnostic classification** for solver failures
- Establishes **conditions for admissible computational claims**
- Distinguishes **solver errors** from **problem ill-posedness**

### 1.3 What SIIP Does NOT Do (Absolute Limits)
- ❌ Certify **physical correctness** or **realism**
- ❌ Guarantee **algorithmic performance** or **speed**
- ❌ Validate **domain-specific physical models**
- ❌ Provide **universal truth claims**

### 1.4 Epistemic Ceiling Declaration
> **SIIP compliance licenses stability-based interpretability claims only; it does not license claims of optimality, realism, or universality. A SIIP-compliant solver is *permitted* to enter physical discourse, not *endorsed* as physically correct.**

## 2. Scope and Domain Definition

### 2.1 Normative Scope
- Single-attractor regimes of **scalar effective energy** solvers
- Systems where fixed-point uniqueness is physically meaningful
- Numerical precision: ε = 10⁻¹² (convergence), δ = 10⁻¹⁰ (perturbation magnitude)

### 2.2 Explicit Exclusions
- Multi-stable systems (phase transitions, bifurcations)
- Chaotic or strongly non-linear regimes
- Matrix or functional SCF formulations (deferred to future versions)

### 2.3 Domain 𝒟 Definition (Anti-Gaming & Traceability Clause)
The domain 𝒟 SHALL be constructed empirically from the union of:
1. Randomized initializations in **physically plausible ranges**
2. Perturbation neighborhoods around candidate fixed points

**Artificial restriction** of 𝒟 to enforce convergence is **PROHIBITED**. 𝒟 MUST reflect the intended physical parameter space, not an artificially constructed convergence basin.

**Traceability Requirement:** The construction of 𝒟, including the rationale for "physically plausible ranges," MUST be documented and reproducible. Justification MUST cite physical constraints (e.g., density positivity, particle conservation) rather than convergence success.

## 3. The Axioms of Epistemic Stability

### 3.1 The Four Mathematical Axioms

**Axiom 1 (Convergence)**
For any valid initial guess E₀ ∈ 𝒟, the sequence Eₙ MUST converge to a finite limit E* within N_max iterations and tolerance ε.

**Axiom 2 (Uniqueness under Declared Invariants)**
All convergent trajectories from different E₀ ∈ 𝒟 MUST lead to **epistemically equivalent fixed points** (within ε) under the declared invariants of the model. Two fixed points are considered epistemically equivalent if they differ only by symmetries or gauges explicitly declared as physically indistinguishable in the model.

**Axiom 3 (Local Contraction)**
In a neighborhood U(E*) ⊂ 𝒟 around the fixed point, the map f MUST be a contraction.
That is, ∃ k < 1 such that |f(E) - f(E')| ≤ k |E - E'| for all E,E' ∈ U(E*).
*Operational Note:* This establishes **local epistemic stability**. The contraction metric MAY be solver-induced and is verified empirically in the asymptotic regime.

**Axiom 4 (Idempotence and State Consistency)**
1. **Value Idempotence**: f(E*) = E* within machine precision
2. **State Reproducibility**: The complete solver state S* MUST be reproducible when restarting from (E*, S*), yielding identical trajectories within numerical tolerance

### 3.2 Admissibility Principle (Separate from Axioms)
A solver MUST preserve all **explicitly declared invariants and constraints** of the physical model. Violation of declared constraints renders the solver epistemically inadmissible for that model, regardless of convergence properties.

**Note:** This principle operates at the **model-solver interface**, not at the mathematical fixed-point level.

## 4. Failure Taxonomy v1.2

### 4.1 Class I: Mathematical Invalidity
**M1: Non-Contractive Map**
- Violated Axiom: 3
- Symptom: k ≥ 1 within the neighborhood U(E*)
- Epistemic Verdict: **SOLVER INVALID**

**M2: Empty or Inaccessible Domain**
- Violated Axioms: 1, 2, 3
- Symptom: ∄ E₀ ∈ 𝒟 that converges
- Epistemic Verdict: **PROBLEM ILL-POSED**

### 4.2 Class II: Numerical Instability
**N1: Fixed-Point Drift**
- Violated Axiom: 4.1
- Symptom: f(E*) ≠ E* with |Δ| > machine_epsilon
- Epistemic Verdict: **NUMERICALLY UNRELIABLE**

**N2: Algorithm-Dependent Convergence**
- Violated Axiom: 1
- Symptom: Only converges with specific algorithmic choices
- Epistemic Verdict: **ALGORITHM-CONTINGENT**

**N3: State Inconsistency**
- Violated Axiom: 4.2
- Symptom: Same E* but different solver states on restart
- Epistemic Verdict: **INTERNALLY INCONSISTENT**

### 4.3 Class III: Identifiability Failures
**I1: Multiple Attractors**
- Violated Axiom: 2
- Symptom: Different E₀ → different E* (|ΔE*| > ε)
- Epistemic Verdict: **SYSTEM NON-IDENTIFIABLE**

**I2: Local Instability**
- Violated Axiom: 3
- Symptom: Single attractor but sensitive to perturbations
- Epistemic Verdict: **LOCALLY FRAGILE**

### 4.4 Class IV: Constraint Violation
**C1: Model-Solver Incompatibility**
- Violated: Admissibility Principle
- Symptom: E* violates explicitly declared model constraints
- Epistemic Verdict: **MODEL-SOLVER MISMATCH**

### 4.5 Class V: Diagnostic Indeterminacy
**D1: Resolution-Limited Ambiguity**
- Symptom: Results change qualitatively with increased precision
- Epistemic Verdict: **EPISTEMIC SUSPENSION**

**D2: Boundary Case Indeterminacy**
- Symptom: Borderline results (e.g., k = 0.9999)
- Epistemic Verdict: **INDETERMINATE**

**Clarification on Class V:** An "Epistemic Suspension" or "Indeterminate" verdict prohibits **physical interpretive claims** about the system's state based on the solver output. It DOES NOT prohibit reporting the diagnostic result itself for methodological purposes.

## 5. Epistemic Decision Procedure
START: Run SIIP Tests
│
├─▶ ANY TEST FAILS → Classify Failure:
│ │
│ ├─▶ CLASS I (Mathematical) → "Invalid Foundation"
│ │ ├─▶ M1: Redesign solver from first principles
│ │ └─▶ M2: Re-examine problem formulation
│ │
│ ├─▶ CLASS II (Numerical) → "Implementation Issue"
│ │ ├─▶ N1: Increase numerical precision
│ │ ├─▶ N2: Document algorithm dependence clearly
│ │ └─▶ N3: Fix state management
│ │
│ ├─▶ CLASS III (Identifiability) → "Interpretation Limited"
│ │ ├─▶ I1: Map phase diagram, no unique state claims
│ │ └─▶ I2: Report stability radius, only local claims
│ │
│ ├─▶ CLASS IV (Constraint) → "Internal Inconsistency"
│ │ └─▶ C1: Reconcile model constraints with solver
│ │
│ └─▶ CLASS V (Indeterminacy) → "Epistemic Suspension"
│ └─▶ No physical claim permitted at any scale
│
├─▶ ADMISSIBILITY PRINCIPLE VIOLATED → CLASS IV
│ └─▶ C1: Model-Solver Mismatch
│
└─▶ ALL TESTS PASS + ADMISSIBILITY SATISFIED → "Epistemically Admissible"
│
├─▶ Physical claims PERMITTED within proven stability bounds
├─▶ Still requires domain-specific physical validation
└─▶ Ready for scientific discourse with explicit epistemic qualifications

## 6. Validation Protocol (Implementation Roadmap)

### Phase 1: Keystone Tests (Must Pass)
- **SIIP-09 (Idempotence)**: ΔE < 10⁻¹³ on restart, ≤2 iterations

### Phase 2: Basin Characterization (Must Pass)
- **SIIP-01 (Basic Convergence)**: From bare energy to E*
- **SIIP-02 (Reference Validation)**: Match reference if available (optional)
- **SIIP-04 (Global Uniqueness)**: Random initializations → same E*
- **SIIP-03 (Perturbation Robustness)**: Small δ → same E*

### Phase 3: Mathematical Rigor (Must Pass)
- **SIIP-08 (Contraction Mapping)**: Empirical k < 0.9 in neighborhood U(E*). *[Margin ensures clear contraction]*
- **SIIP-05 (Hysteresis Detection)**: Forward-backward sweep consistency
- **SIIP-06 (Algorithmic Invariance)**: Independent of numerical parameters

### Phase 4: Advanced Validation (Informative / Optional)
- **SIIP-07 (Noise Tolerance)**: Convergence under stochastic perturbations
- **SIIP-10 (Scalability)**: N > 1000 without degradation. *[Implementation-dependent benchmark]*

## 7. Compliance Framework

### 7.1 Compliance Criteria
A solver is **SIIP-compliant** if and only if:
1. All applicable tests in **Phase 1, 2, and 3** return PASS
2. Admissibility Principle is satisfied
3. No Class V indeterminacy requires epistemic suspension

### 7.2 Epistemic Verdict Mapping (Normative)
| Failure Class | Epistemic Status (within SIIP) | Physical Interpretation | Allowed Next Steps |
|--------------|------------------|------------------------|-------------------|
| **Class I** | INVALID | PROHIBITED | Stop computation, redesign or reformulate |
| **Class II** | UNRELIABLE | PROHIBITED | Fix implementation, document limitations |
| **Class III** | LIMITED | RESTRICTED (as specified) | Report bounds, no extrapolation |
| **Class IV** | INCOMPATIBLE | PROHIBITED | Reconcile model and solver |
| **Class V** | INDETERMINATE | SUSPENDED | No interpretive claim permitted, seek alternative methods |

### 7.3 Implementation Requirements
- MUST expose: `solve_from_guess()`, `one_iteration()`, trajectory logging
- MUST use: `approx_eq()` with relative + absolute tolerances
- SHOULD allow: damping bypass at fixed points
- **MUST document:** Which SIIP axioms are assumed for each claim and the traceable construction of domain 𝒟

## 8. Versioning and Amendments

- **Major version**: Breaking changes to axioms or compliance criteria
- **Minor version**: Additional tests or refined tolerances  
- **Patch**: Clarifications or non-normative additions

**This document freezes SIIP v1.2.1 for implementation and research use.**
