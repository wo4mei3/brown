#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>

void main() {
    int x = 10;
    double y = 3.14;
    bool flag = true;
    int *ptr_int = malloc(sizeof(int));
    int **ptr_ptr = malloc(sizeof(int));
    int arr = 5;
    free(ptr_int);
    free(ptr_ptr);
}

