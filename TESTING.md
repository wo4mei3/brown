# Testing the Brown Compiler

## Quick Start

### 1. Build the compiler
```bash
cargo build --release
```

### 2. Run quick tests
```bash
./quick_test.sh
```

This runs all example programs and verifies they generate correct C code that compiles with GCC.

## Available Test Scripts

### `quick_test.sh` - Fast validation (30 seconds)
Runs essential tests to verify the compiler works:
```bash
./quick_test.sh
```

**Tests:**
- Compiler exists and is executable
- All 12 Brown example programs compile
- Array of pointers `[4]*i32` → `int *arr_ptr[4]`
- Pointer to array `*[3]i32` → `int (*ptr_arr)[3]`
- Double pointer `**i32` → `int **d`
- Regular array `[5]i32` → `int arr[5]`
- All generated C code compiles with GCC

### `compile_example.sh` - Manual testing
Compile a specific example and see the generated C code:
```bash
./compile_example.sh unified_type_test.brown
./compile_example.sh array_of_ptrs.brown
./compile_example.sh ptr_to_array.brown
```

Without arguments, defaults to `simple_type.brown`.

## Manual Testing

### Compile a Brown program to C
```bash
./target/debug/brown examples/unified_type_test.brown
```

Output: `examples/unified_type_test.c`

### Compile the generated C code
```bash
gcc -Wall -c examples/unified_type_test.c -o /tmp/test.o
```

### Run the C program
```bash
gcc examples/unified_type_test.c -o /tmp/prog
/tmp/prog
```

## Test Coverage

### Type System Tests

| Type Syntax | Brown | Generated C | Status |
|------------|-------|-------------|--------|
| Base type | `i32` | `int` | ✓ |
| Pointer | `*i32` | `int*` | ✓ |
| Pointer to pointer | `**i32` | `int**` | ✓ |
| Array | `[5]i32` | `int[5]` | ✓ |
| Multidimensional array | `[3][4]i32` | `int[3][4]` | ✓ |
| Pointer to array | `*[5]i32` | `int(*)[5]` | ✓ |
| Array of pointers | `[4]*i32` | `int*[4]` | ✓ |

### Example Programs

Located in `examples/`:

1. **simple_type.brown** - Basic type declarations
2. **type_explicit.brown** - Explicit pointer types
3. **array_test.brown** - Array operations
4. **array_ptr_test.brown** - Arrays and pointers
5. **array_of_ptrs.brown** - Array of pointers `[4]*i32`
6. **ptr_to_array.brown** - Pointer to array `*[3]i32`
7. **heap_test.brown** - Memory allocation with malloc/free
8. **test.brown** - General functionality
9. **test_pointers.brown** - Multiple pointer levels
10. **advanced_test.brown** - Recursion and complex control flow
11. **unified_type_test.brown** - Basic unified syntax
12. **unified_comprehensive.brown** - Comprehensive type system demo

## Understanding the Generated C Code

### Example 1: Array of Pointers

**Brown source:**
```brown
let arr_ptr: [4]*i32 = [0, 0, 0, 0];
```

**Generated C:**
```c
int *arr_ptr[4] = {0, 0, 0, 0};
```

This declares an array of 4 pointers to int.

### Example 2: Pointer to Array

**Brown source:**
```brown
let ptr_arr: *[5]i32 = malloc([5]i32);
```

**Generated C:**
```c
int (*ptr_arr)[5] = malloc(sizeof(int[5]));
```

This declares a pointer to an array of 5 ints.

### Example 3: Multiple Pointers

**Brown source:**
```brown
let dptr: **i32 = malloc(*i32);
```

**Generated C:**
```c
int **dptr = malloc(sizeof(int*));
```

This declares a pointer to a pointer to int.

## Troubleshooting

### "Compiler not found"
```bash
cargo build --release
```

### Generated C code won't compile
Check the error message from GCC. Common issues:
- Array size mismatch in initialization
- Incorrect pointer syntax

### Test script permission denied
```bash
chmod +x quick_test.sh compile_example.sh
```

## Performance

- **Compiler build time:** ~1 second
- **Full test suite:** ~30 seconds
- **Single program compilation:** <100ms

## Supported Features

✓ Base types: i32, f64, bool, char, string, void  
✓ Pointers: single and multiple levels  
✓ Arrays: single and multidimensional  
✓ Mixed: pointers to arrays, arrays of pointers  
✓ Functions: declaration and calling  
✓ Control flow: if/else, while, for  
✓ Operators: arithmetic, logical, bitwise  
✓ Memory: malloc and free  
✓ Type inference  

## Compiler Statistics

- **Language:** Rust
- **Lines of code:** 2,472
- **Components:** Lexer, Parser, AST, Semantic Analyzer, Code Generator
- **Target language:** C
