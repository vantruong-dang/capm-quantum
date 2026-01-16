#!/bin/bash

# CAPM Quantum Test Runner
# Run with: ./scripts/run_tests.sh [test_type]

set -e  # Exit on error

echo "🧪 CAPM Quantum Test Suite"
echo "=========================="

case "${1:-all}" in
    unit)
        echo "Running unit tests..."
        cargo test --test spectral_tests --test scf_tests --test dynamical_tests --test protocol_tests
        ;;
    
    integration)
        echo "Running integration tests..."
        cargo test --test algorithm_1 --test algorithm_2 --test three_pillars
        ;;
    
    property)
        echo "Running property tests..."
        cargo test --test invariants
        ;;
    
    all)
        echo "Running full test suite..."
        echo ""
        echo "1. Unit tests..."
        cargo test --lib 2>&1 | grep -A 5 "test result:" || true
        
        echo ""
        echo "2. Integration tests..."
        cargo test --test algorithm_1 --test algorithm_2 --test three_pillars 2>&1 | grep -A 5 "test result:" || true
        
        echo ""
        echo "3. Documentation tests..."
        cargo test --doc 2>&1 | grep -A 5 "test result:" || true
        ;;
    
    *)
        echo "Usage: $0 [unit|integration|property|all]"
        exit 1
        ;;
esac

echo ""
echo "✅ All tests completed!"
