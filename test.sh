#!/bin/bash

# Brown Compiler Test Suite
# Usage: ./test.sh [all|compile|run|check]

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Test statistics
TOTAL=0
PASSED=0
FAILED=0

# Helper functions
print_header() {
    echo -e "${BLUE}========================================${NC}"
    echo -e "${BLUE}$1${NC}"
    echo -e "${BLUE}========================================${NC}"
}

print_success() {
    echo -e "${GREEN}✓ $1${NC}"
    ((PASSED++))
}

print_error() {
    echo -e "${RED}✗ $1${NC}"
    ((FAILED++))
}

print_test() {
    echo -e "${YELLOW}[TEST]${NC} $1"
}

# Test: Compile Rust compiler
test_compiler_build() {
    print_header "Testing Compiler Build"
    ((TOTAL++))
    
    if cargo build --quiet 2>&1; then
        print_success "Compiler builds without errors"
    else
        print_error "Compiler build failed"
        return 1
    fi
}

# Test: Compile all Brown programs
test_brown_compilation() {
    print_header "Testing Brown Program Compilation"
    
    for brown_file in examples/*.brown; do
        ((TOTAL++))
        filename=$(basename "$brown_file")
        print_test "Compiling $filename"
        
        if output=$(cargo run --quiet -- "$brown_file" 2>&1); then
            if echo "$output" | grep -q "Compilation successful"; then
                print_success "$filename"
            else
                print_error "$filename - No success message"
            fi
        else
            print_error "$filename - Compilation failed"
        fi
    done
}

# Test: Verify C code generation
test_c_code_generation() {
    print_header "Testing C Code Generation"
    
    # Test: Array of pointers [4]*i32
    ((TOTAL++))
    print_test "Array of pointers [4]*i32 -> int *name[4]"
    if grep -q "int \*arr_ptr\[4\]" examples/array_of_ptrs.c; then
        print_success "Array of pointers"
    else
        print_error "Array of pointers - wrong output"
        cat examples/array_of_ptrs.c | grep -A2 "void main"
    fi
    
    # Test: Pointer to array *[5]i32
    ((TOTAL++))
    print_test "Pointer to array *[5]i32 -> int (*name)[5]"
    if grep -q "int (\*ptr_arr)\[5\]" examples/ptr_to_array.c; then
        print_success "Pointer to array"
    else
        print_error "Pointer to array - wrong output"
        cat examples/ptr_to_array.c | grep -A2 "void main"
    fi
    
    # Test: Double pointer **i32
    ((TOTAL++))
    print_test "Double pointer **i32 -> int **name"
    if grep -q "int \*\*d" examples/test_pointers.c; then
        print_success "Double pointer"
    else
        print_error "Double pointer - wrong output"
        cat examples/test_pointers.c | grep -A2 "void main"
    fi
    
    # Test: Regular array [5]i32
    ((TOTAL++))
    print_test "Regular array [5]i32 -> int name[5]"
    if grep -q "int arr\[5\]" examples/unified_type_test.c; then
        print_success "Regular array"
    else
        print_error "Regular array - wrong output"
        cat examples/unified_type_test.c | grep -A2 "void main"
    fi
}

# Test: GCC compilation
test_gcc_compilation() {
    print_header "Testing GCC Compilation"
    
    for c_file in examples/*.c; do
        ((TOTAL++))
        filename=$(basename "$c_file")
        print_test "Compiling $filename with GCC"
        
        if gcc -c -Wall "$c_file" -o /tmp/test.o 2>&1 | grep -q "error:"; then
            print_error "$filename - GCC compilation failed"
        else
            print_success "$filename"
        fi
    done
}

# Test: Specific type combinations
test_type_combinations() {
    print_header "Testing Type Combinations"
    
    # Create a temporary test file
    cat > /tmp/type_test.brown << 'EOF'
fn main() {
    let i: i32 = 0;
    let p: *i32 = malloc(i32);
    let pp: **i32 = malloc(*i32);
    let a: [5]i32 = [0, 0, 0, 0, 0];
    let pa: *[3]i32 = malloc([3]i32);
    let ap: [2]*i32 = [0, 0];
    free(pp);
    free(p);
    free(pa);
}
EOF

    ((TOTAL++))
    print_test "Type combinations"
    
    if cargo run --quiet -- /tmp/type_test.brown > /tmp/type_test.c 2>&1; then
        if gcc -c -Wall /tmp/type_test.c -o /tmp/test.o 2>&1 | grep -q "error:"; then
            print_error "Generated C code has errors"
        else
            print_success "Type combinations"
        fi
    else
        print_error "Failed to compile type test"
    fi
}

# Print summary
print_summary() {
    print_header "Test Summary"
    echo "Total:  $TOTAL"
    echo -e "Passed: ${GREEN}$PASSED${NC}"
    echo -e "Failed: ${RED}$FAILED${NC}"
    
    if [ $FAILED -eq 0 ]; then
        echo -e "\n${GREEN}All tests passed!${NC}"
        return 0
    else
        echo -e "\n${RED}Some tests failed!${NC}"
        return 1
    fi
}

# Main
main() {
    case "${1:-all}" in
        all)
            test_compiler_build
            test_brown_compilation
            test_c_code_generation
            test_gcc_compilation
            test_type_combinations
            ;;
        compile)
            test_compiler_build
            test_brown_compilation
            ;;
        run)
            test_c_code_generation
            test_gcc_compilation
            ;;
        check)
            test_type_combinations
            ;;
        *)
            echo "Usage: $0 [all|compile|run|check]"
            echo ""
            echo "  all     - Run all tests (default)"
            echo "  compile - Test compiler and Brown program compilation"
            echo "  run     - Test C code generation and GCC compilation"
            echo "  check   - Run type combination checks"
            exit 1
            ;;
    esac
    
    print_summary
}

main "$@"
