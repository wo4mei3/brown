#!/bin/bash

# Brown Compiler Quick Test
# Usage: ./quick_test.sh

cd "$(dirname "$0")" || exit 1

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m'

PASS=0
FAIL=0

echo -e "${BLUE}=== Brown Compiler Test Suite ===${NC}\n"

# Test 1: Check if compiler is built
echo "1. Checking if compiler is built..."
if [ -f "target/debug/brown" ]; then
    echo -e "${GREEN}✓${NC} Compiler found\n"
    ((PASS++))
else
    echo -e "${RED}✗${NC} Compiler not found. Run: cargo build\n"
    ((FAIL++))
    exit 1
fi

# Test 2: Compile Brown programs
echo "2. Compiling Brown programs..."
brown_count=0
brown_ok=0
for f in examples/*.brown; do
    ((brown_count++))
    if ./target/debug/brown "$f" > /dev/null 2>&1; then
        ((brown_ok++))
    fi
done
if [ "$brown_ok" -eq "$brown_count" ]; then
    echo -e "${GREEN}✓${NC} All $brown_count Brown programs compiled\n"
    ((PASS++))
else
    echo -e "${RED}✗${NC} Only $brown_ok of $brown_count programs compiled\n"
    ((FAIL++))
fi

# Test 3: Array of pointers
echo "3. Testing array of pointers [4]*i32..."
if grep -q "int \*arr_ptr\[4\]" examples/array_of_ptrs.c 2>/dev/null; then
    echo -e "${GREEN}✓${NC} Generated: int *arr_ptr[4]\n"
    ((PASS++))
else
    echo -e "${RED}✗${NC} Wrong output\n"
    ((FAIL++))
fi

# Test 4: Pointer to array
echo "4. Testing pointer to array *[3]i32..."
if grep -q "int.*(\*ptr_arr)\[3\]" examples/ptr_to_array.c 2>/dev/null; then
    echo -e "${GREEN}✓${NC} Generated: int (*ptr_arr)[3]\n"
    ((PASS++))
else
    echo -e "${RED}✗${NC} Wrong output\n"
    ((FAIL++))
fi

# Test 5: Double pointer
echo "5. Testing double pointer **i32..."
if grep -q "int \*\*d" examples/test_pointers.c 2>/dev/null; then
    echo -e "${GREEN}✓${NC} Generated: int **d\n"
    ((PASS++))
else
    echo -e "${RED}✗${NC} Wrong output\n"
    ((FAIL++))
fi

# Test 6: Regular array
echo "6. Testing regular array [5]i32..."
if grep -q "int arr\[5\]" examples/unified_type_test.c 2>/dev/null; then
    echo -e "${GREEN}✓${NC} Generated: int arr[5]\n"
    ((PASS++))
else
    echo -e "${RED}✗${NC} Wrong output\n"
    ((FAIL++))
fi

# Test 7: GCC compilation
echo "7. Compiling generated C code with GCC..."
c_ok=0
c_total=0
for f in examples/*.c; do
    ((c_total++))
    if gcc -c -Wall "$f" -o /tmp/test.o 2>&1 | grep -q "error:"; then
        :
    else
        ((c_ok++))
    fi
done
if [ "$c_ok" -eq "$c_total" ]; then
    echo -e "${GREEN}✓${NC} All $c_total generated C files compile with GCC\n"
    ((PASS++))
else
    echo -e "${RED}✗${NC} Only $c_ok of $c_total C files compile\n"
    ((FAIL++))
fi

# Summary
echo -e "${BLUE}=== Summary ===${NC}"
echo -e "Passed: ${GREEN}$PASS${NC}"
echo -e "Failed: ${RED}$FAIL${NC}"

if [ $FAIL -eq 0 ]; then
    echo -e "\n${GREEN}All tests passed!${NC}\n"
    exit 0
else
    echo -e "\n${RED}Some tests failed!${NC}\n"
    exit 1
fi
