#!/bin/bash
# Quick start script for d3plot-py

set -e

echo "=========================================="
echo "d3plot-py Quick Start"
echo "=========================================="
echo ""

# Check if we're in the right directory
if [ ! -f "pyproject.toml" ]; then
    echo "Error: Run this script from d3plot-py directory"
    exit 1
fi

# Create virtual environment
echo "[1/4] Creating virtual environment with uv..."
uv venv

# Activate and install maturin
echo "[2/4] Installing maturin..."
source .venv/bin/activate
uv pip install maturin numpy

# Build the package
echo "[3/4] Building d3plot-py..."
PYO3_USE_ABI3_FORWARD_COMPATIBILITY=1 maturin develop --release

# Run test
echo "[4/4] Running tests..."
python test_basic.py

echo ""
echo "=========================================="
echo "✅ Setup complete!"
echo "=========================================="
echo ""
echo "To use d3plot-py:"
echo "  source .venv/bin/activate"
echo "  python"
echo "  >>> from d3plot_py import D3plot"
echo "  >>> d3plot = D3plot.open('path/to/d3plot')"
echo ""
