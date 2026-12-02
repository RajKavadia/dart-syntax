// Single-file parse benchmark (~4 KiB of supported Dart syntax).
library benchmark_syntax;

import 'dart:async';

int add(int a, int b) {
  return a + b;
}

Future<int> sumAsync(int a, int b) async {
  return a + b;
}

void benchRunAll() {
  benchUnit00(1);
  benchUnit01(1);
  benchUnit02(1);
  benchUnit03(1);
  benchUnit04(1);
  benchUnit05(1);
  benchUnit06(1);
  benchUnit07(1);
  benchUnit08(1);
  benchUnit09(1);
  benchUnit10(1);
  benchUnit11(1);
  benchUnit12(1);
  benchUnit13(1);
  benchUnit14(1);
  benchUnit15(1);
  benchUnit16(1);
  benchUnit17(1);
  benchUnit18(1);
  benchUnit19(1);
  benchUnit20(1);
  benchUnit21(1);
  benchUnit22(1);
  benchUnit23(1);
  benchUnit24(1);
  benchUnit25(1);
  benchUnit26(1);
  benchUnit27(1);
  benchUnit28(1);
  benchUnit29(1);
  benchUnit30(1);
  benchUnit31(1);
}

int benchUnit00(int n) {
  return n + add(n, 1);
}
int benchUnit01(int n) {
  return n + add(n, 2);
}
int benchUnit02(int n) {
  return n + add(n, 3);
}
int benchUnit03(int n) {
  return n + add(n, 4);
}
int benchUnit04(int n) {
  return n + add(n, 5);
}
int benchUnit05(int n) {
  return n + add(n, 6);
}
int benchUnit06(int n) {
  return n + add(n, 7);
}
int benchUnit07(int n) {
  return n + add(n, 8);
}
int benchUnit08(int n) {
  return n + add(n, 9);
}
int benchUnit09(int n) {
  return n + add(n, 10);
}
int benchUnit10(int n) {
  return n + add(n, 11);
}
int benchUnit11(int n) {
  return n + add(n, 12);
}
int benchUnit12(int n) {
  return n + add(n, 13);
}
int benchUnit13(int n) {
  return n + add(n, 14);
}
int benchUnit14(int n) {
  return n + add(n, 15);
}
int benchUnit15(int n) {
  return n + add(n, 16);
}
int benchUnit16(int n) {
  return n + add(n, 17);
}
int benchUnit17(int n) {
  return n + add(n, 18);
}
int benchUnit18(int n) {
  return n + add(n, 19);
}
int benchUnit19(int n) {
  return n + add(n, 20);
}
int benchUnit20(int n) {
  return n + add(n, 21);
}
int benchUnit21(int n) {
  return n + add(n, 22);
}
int benchUnit22(int n) {
  return n + add(n, 23);
}
int benchUnit23(int n) {
  return n + add(n, 24);
}
int benchUnit24(int n) {
  return n + add(n, 25);
}
int benchUnit25(int n) {
  return n + add(n, 26);
}
int benchUnit26(int n) {
  return n + add(n, 27);
}
int benchUnit27(int n) {
  return n + add(n, 28);
}
int benchUnit28(int n) {
  return n + add(n, 29);
}
int benchUnit29(int n) {
  return n + add(n, 30);
}
int benchUnit30(int n) {
  return n + add(n, 31);
}
int benchUnit31(int n) {
  return n + add(n, 32);
}

class Greeter extends Object with Greeting implements Named {
  final String name;

  void hello(String title) {
    if (name != '') {
      return;
    }
  }

  int get size => 1;
}

mixin Greeting on Object {
  int get size;
}

enum Color {
  red,
  blue,
}
// Single-file parse benchmark (~4 KiB of supported Dart syntax).
library benchmark_syntax;

import 'dart:async';

int add(int a, int b) {
  return a + b;
}

Future<int> sumAsync(int a, int b) async {
  return a + b;
}

void benchRunAll() {
  benchUnit00(1);
  benchUnit01(1);
  benchUnit02(1);
  benchUnit03(1);
  benchUnit04(1);
  benchUnit05(1);
  benchUnit06(1);
  benchUnit07(1);
  benchUnit08(1);
  benchUnit09(1);
  benchUnit10(1);
  benchUnit11(1);
  benchUnit12(1);
  benchUnit13(1);
  benchUnit14(1);
  benchUnit15(1);
  benchUnit16(1);
  benchUnit17(1);
  benchUnit18(1);
  benchUnit19(1);
  benchUnit20(1);
  benchUnit21(1);
  benchUnit22(1);
  benchUnit23(1);
  benchUnit24(1);
  benchUnit25(1);
  benchUnit26(1);
  benchUnit27(1);
  benchUnit28(1);
  benchUnit29(1);
  benchUnit30(1);
  benchUnit31(1);
}

int benchUnit00(int n) {
  return n + add(n, 1);
}
int benchUnit01(int n) {
  return n + add(n, 2);
}
int benchUnit02(int n) {
  return n + add(n, 3);
}
int benchUnit03(int n) {
  return n + add(n, 4);
}
int benchUnit04(int n) {
  return n + add(n, 5);
}
int benchUnit05(int n) {
  return n + add(n, 6);
}
int benchUnit06(int n) {
  return n + add(n, 7);
}
int benchUnit07(int n) {
  return n + add(n, 8);
}
int benchUnit08(int n) {
  return n + add(n, 9);
}
int benchUnit09(int n) {
  return n + add(n, 10);
}
int benchUnit10(int n) {
  return n + add(n, 11);
}
int benchUnit11(int n) {
  return n + add(n, 12);
}
int benchUnit12(int n) {
  return n + add(n, 13);
}
int benchUnit13(int n) {
  return n + add(n, 14);
}
int benchUnit14(int n) {
  return n + add(n, 15);
}
int benchUnit15(int n) {
  return n + add(n, 16);
}
int benchUnit16(int n) {
  return n + add(n, 17);
}
int benchUnit17(int n) {
  return n + add(n, 18);
}
int benchUnit18(int n) {
  return n + add(n, 19);
}
int benchUnit19(int n) {
  return n + add(n, 20);
}
int benchUnit20(int n) {
  return n + add(n, 21);
}
int benchUnit21(int n) {
  return n + add(n, 22);
}
int benchUnit22(int n) {
  return n + add(n, 23);
}
int benchUnit23(int n) {
  return n + add(n, 24);
}
int benchUnit24(int n) {
  return n + add(n, 25);
}
int benchUnit25(int n) {
  return n + add(n, 26);
}
int benchUnit26(int n) {
  return n + add(n, 27);
}
int benchUnit27(int n) {
  return n + add(n, 28);
}
int benchUnit28(int n) {
  return n + add(n, 29);
}
int benchUnit29(int n) {
  return n + add(n, 30);
}
int benchUnit30(int n) {
  return n + add(n, 31);
}
int benchUnit31(int n) {
  return n + add(n, 32);
}

class Greeter extends Object with Greeting implements Named {
  final String name;

  void hello(String title) {
    if (name != '') {
      return;
    }
  }

  int get size => 1;
}

mixin Greeting on Object {
  int get size;
}

enum Color {
  red,
  blue,
}
// Single-file parse benchmark (~4 KiB of supported Dart syntax).
library benchmark_syntax;

import 'dart:async';

int add(int a, int b) {
  return a + b;
}

Future<int> sumAsync(int a, int b) async {
  return a + b;
}

void benchRunAll() {
  benchUnit00(1);
  benchUnit01(1);
  benchUnit02(1);
  benchUnit03(1);
  benchUnit04(1);
  benchUnit05(1);
  benchUnit06(1);
  benchUnit07(1);
  benchUnit08(1);
  benchUnit09(1);
  benchUnit10(1);
  benchUnit11(1);
  benchUnit12(1);
  benchUnit13(1);
  benchUnit14(1);
  benchUnit15(1);
  benchUnit16(1);
  benchUnit17(1);
  benchUnit18(1);
  benchUnit19(1);
  benchUnit20(1);
  benchUnit21(1);
  benchUnit22(1);
  benchUnit23(1);
  benchUnit24(1);
  benchUnit25(1);
  benchUnit26(1);
  benchUnit27(1);
  benchUnit28(1);
  benchUnit29(1);
  benchUnit30(1);
  benchUnit31(1);
}

int benchUnit00(int n) {
  return n + add(n, 1);
}
int benchUnit01(int n) {
  return n + add(n, 2);
}
int benchUnit02(int n) {
  return n + add(n, 3);
}
int benchUnit03(int n) {
  return n + add(n, 4);
}
int benchUnit04(int n) {
  return n + add(n, 5);
}
int benchUnit05(int n) {
  return n + add(n, 6);
}
int benchUnit06(int n) {
  return n + add(n, 7);
}
int benchUnit07(int n) {
  return n + add(n, 8);
}
int benchUnit08(int n) {
  return n + add(n, 9);
}
int benchUnit09(int n) {
  return n + add(n, 10);
}
int benchUnit10(int n) {
  return n + add(n, 11);
}
int benchUnit11(int n) {
  return n + add(n, 12);
}
int benchUnit12(int n) {
  return n + add(n, 13);
}
int benchUnit13(int n) {
  return n + add(n, 14);
}
int benchUnit14(int n) {
  return n + add(n, 15);
}
int benchUnit15(int n) {
  return n + add(n, 16);
}
int benchUnit16(int n) {
  return n + add(n, 17);
}
int benchUnit17(int n) {
  return n + add(n, 18);
}
int benchUnit18(int n) {
  return n + add(n, 19);
}
int benchUnit19(int n) {
  return n + add(n, 20);
}
int benchUnit20(int n) {
  return n + add(n, 21);
}
int benchUnit21(int n) {
  return n + add(n, 22);
}
int benchUnit22(int n) {
  return n + add(n, 23);
}
int benchUnit23(int n) {
  return n + add(n, 24);
}
int benchUnit24(int n) {
  return n + add(n, 25);
}
int benchUnit25(int n) {
  return n + add(n, 26);
}
int benchUnit26(int n) {
  return n + add(n, 27);
}
int benchUnit27(int n) {
  return n + add(n, 28);
}
int benchUnit28(int n) {
  return n + add(n, 29);
}
int benchUnit29(int n) {
  return n + add(n, 30);
}
int benchUnit30(int n) {
  return n + add(n, 31);
}
int benchUnit31(int n) {
  return n + add(n, 32);
}

class Greeter extends Object with Greeting implements Named {
  final String name;

  void hello(String title) {
    if (name != '') {
      return;
    }
  }

  int get size => 1;
}

mixin Greeting on Object {
  int get size;
}

enum Color {
  red,
  blue,
}
// Single-file parse benchmark (~4 KiB of supported Dart syntax).
library benchmark_syntax;

import 'dart:async';

int add(int a, int b) {
  return a + b;
}

Future<int> sumAsync(int a, int b) async {
  return a + b;
}

void benchRunAll() {
  benchUnit00(1);
  benchUnit01(1);
  benchUnit02(1);
  benchUnit03(1);
  benchUnit04(1);
  benchUnit05(1);
  benchUnit06(1);
  benchUnit07(1);
  benchUnit08(1);
  benchUnit09(1);
  benchUnit10(1);
  benchUnit11(1);
  benchUnit12(1);
  benchUnit13(1);
  benchUnit14(1);
  benchUnit15(1);
  benchUnit16(1);
  benchUnit17(1);
  benchUnit18(1);
  benchUnit19(1);
  benchUnit20(1);
  benchUnit21(1);
  benchUnit22(1);
  benchUnit23(1);
  benchUnit24(1);
  benchUnit25(1);
  benchUnit26(1);
  benchUnit27(1);
  benchUnit28(1);
  benchUnit29(1);
  benchUnit30(1);
  benchUnit31(1);
}

int benchUnit00(int n) {
  return n + add(n, 1);
}
int benchUnit01(int n) {
  return n + add(n, 2);
}
int benchUnit02(int n) {
  return n + add(n, 3);
}
int benchUnit03(int n) {
  return n + add(n, 4);
}
int benchUnit04(int n) {
  return n + add(n, 5);
}
int benchUnit05(int n) {
  return n + add(n, 6);
}
int benchUnit06(int n) {
  return n + add(n, 7);
}
int benchUnit07(int n) {
  return n + add(n, 8);
}
int benchUnit08(int n) {
  return n + add(n, 9);
}
int benchUnit09(int n) {
  return n + add(n, 10);
}
int benchUnit10(int n) {
  return n + add(n, 11);
}
int benchUnit11(int n) {
  return n + add(n, 12);
}
int benchUnit12(int n) {
  return n + add(n, 13);
}
int benchUnit13(int n) {
  return n + add(n, 14);
}
int benchUnit14(int n) {
  return n + add(n, 15);
}
int benchUnit15(int n) {
  return n + add(n, 16);
}
int benchUnit16(int n) {
  return n + add(n, 17);
}
int benchUnit17(int n) {
  return n + add(n, 18);
}
int benchUnit18(int n) {
  return n + add(n, 19);
}
int benchUnit19(int n) {
  return n + add(n, 20);
}
int benchUnit20(int n) {
  return n + add(n, 21);
}
int benchUnit21(int n) {
  return n + add(n, 22);
}
int benchUnit22(int n) {
  return n + add(n, 23);
}
int benchUnit23(int n) {
  return n + add(n, 24);
}
int benchUnit24(int n) {
  return n + add(n, 25);
}
int benchUnit25(int n) {
  return n + add(n, 26);
}
int benchUnit26(int n) {
  return n + add(n, 27);
}
int benchUnit27(int n) {
  return n + add(n, 28);
}
int benchUnit28(int n) {
  return n + add(n, 29);
}
int benchUnit29(int n) {
  return n + add(n, 30);
}
int benchUnit30(int n) {
  return n + add(n, 31);
}
int benchUnit31(int n) {
  return n + add(n, 32);
}

class Greeter extends Object with Greeting implements Named {
  final String name;

  void hello(String title) {
    if (name != '') {
      return;
    }
  }

  int get size => 1;
}

mixin Greeting on Object {
  int get size;
}

enum Color {
  red,
  blue,
}