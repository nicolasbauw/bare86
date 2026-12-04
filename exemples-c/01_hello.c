/* SPDX-License-Identifier: GPL-3.0-or-later */
/* Example 1: "Hello world" in text mode (console).
 *
 * Build (see build.sh): wcl386 -bt=dos 01_hello.c
 * Run:                  bare86 01_hello.exe
 */
#include <stdio.h>

int main(void)
{
    printf("Hello, DOS!\n");
    printf("Hello world, from a 32-bit protected mode program.\n");
    return 0;
}
