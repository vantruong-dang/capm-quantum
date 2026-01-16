# Scaling Theory Formalization
**Version 1.0**  
*Author: Đặng Văn Trường*  
*Project: CAPM Quantum*

## Overview

This document formalizes the scaling relationships for CAPM stability analysis.

## Key Scaling Relations

### Critical Coupling

The critical coupling γ_c scales as:

```
γ_c = O(Δ / √d_eff)
```

where:
- Δ = bare spectral gap
- d_eff = effective dimension of Q-space

### Validity Regime

The stability analysis is valid when:

1. **Coupling strength:** γ ∈ [0, γ_max] with γ_max = O(Δ/√d_eff)
2. **Sparsity:** d_eff_bare < N/10
3. **Energetic separation:** |E_P - ε_k| > η for all Q-space eigenvalues ε_k

## Implementation

These scaling relations guide the parameter selection in Algorithm 1.
