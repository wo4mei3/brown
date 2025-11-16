#!/bin/bash

# Detailed compilation and execution test
# Shows exactly how to compile and test each example

cd "$(dirname "$0")" || exit 1

BROWN_CMD="./target/debug/brown"

if [ ! -f "$BROWN_CMD" ]; then
    echo "Error: Compiler not found at $BROWN_CMD"
    echo "Run: cargo build"
    exit 1
fi

echo "Brown Compiler - Manual Test Guide"
echo "===================================="
echo ""
echo "This script shows how to manually test the compiler."
echo ""

# Compile example
example="${1:-simple_type.brown}"
if [ ! -f "examples/$example" ]; then
    echo "Example file not found: examples/$example"
    echo ""
    echo "Available examples:"
    ls -1 examples/*.brown | sed 's|examples/|  - |'
    exit 1
fi

echo "Step 1: Compile Brown source to C"
echo "Command: $BROWN_CMD examples/$example"
echo ""

if $BROWN_CMD "examples/$example"; then
    c_file="examples/${example%.brown}.c"
    echo ""
    echo "Step 2: View generated C code"
    echo "Command: cat $c_file"
    echo ""
    cat "$c_file"
    echo ""
    echo "Step 3: Compile C code with GCC"
    echo "Command: gcc -Wall -c $c_file -o /tmp/test.o"
    echo ""
    
    if gcc -Wall -c "$c_file" -o /tmp/test.o 2>&1; then
        echo "✓ C code compiled successfully"
        echo ""
        echo "You can also:"
        echo "  - Link and run: gcc $c_file -o /tmp/prog && /tmp/prog"
        echo "  - View assembly: objdump -d /tmp/test.o"
        echo "  - Check symbols: nm /tmp/test.o"
    else
        echo "✗ C code compilation failed"
        exit 1
    fi
else
    echo "✗ Brown compilation failed"
    exit 1
fi
