#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>

int factorial(int n) {
    if ((n <= 1)) {
        return 1;
    }
    return (n * factorial((n - 1)));
}

void main() {
    int a = 10;
    int b = 20;
    int sum = (a + b);
    int fact5 = factorial(5);
    if ((fact5 > 100)) {
        int large = fact5;
    } else {
        int small = fact5;
    }
    int x = 0;
    while ((x < 5)) {
        x = (x + 1);
    }
}

