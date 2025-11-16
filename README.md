# Brown Programming Language Compiler

Cのような手動メモリ管理を持つシンプルなプログラミング言語のコンパイラです。Brown言語をRustで実装し、C言語のコードに トランスパイルします。

## 特徴

- **Cのようなメモリ管理**: 所有権システムなし、手動でメモリを管理
- **ヒープメモリ管理**: `malloc`と`free`による動的メモリ割り当て
- **静的型システム**: 関数、変数、構造体の型チェック
- **基本的な言語機能**:
  - 関数定義と呼び出し
  - 変数宣言（`let`, `const`）
  - 型明示的な型宣言またはインタプリタによる型推論
  - 制御構造（if/else, while）
  - ポインタと参照
  - 構造体とEnum
  - キャスト演算子
  - **ヒープ割り当て`malloc`と`free`**

## ビルド

```bash
cd /home/wo4mei3/brown
cargo build --release
```

## 使用方法

```bash
# Brown言語ファイルをCコードにコンパイル
cargo run -- input.brown -o output.c

# 例
cargo run -- examples/test.brown -o examples/test.c
```

## 言語の仕様

### 基本データ型

```brown
i32      // 32-bit 整数
f64      // 64-bit 浮動小数点
bool     // 真偽値
char     // 文字
str      // 文字列
void     // 戻り値なし
*T       // ポインタ型
T[N]     // 配列型（N個の要素）
```

### 関数定義

```brown
fn add(x: i32, y: i32) -> i32 {
    return x + y;
}
```

### 変数宣言

```brown
let x: i32 = 10;           // イミュータブル変数
let mut y: i32 = 20;       // ミュータブル変数
const PI: f64 = 3.14;      // 定数

// ポインタ型
let ptr: *i32 = malloc(i32);
let ptr_ptr: **i32 = malloc(i32);

// 型推論
let z = 42;  // 型は推論される
```

### 配列

```brown
// 配列リテラルと型宣言
let arr: i32[5] = [1, 2, 3, 4, 5];
let flarr: f64[3] = [1.1, 2.2, 3.3];

// 配列要素へのアクセス
let first = arr[0];
let second = arr[1];

// スタック上の配列
let buffer: char[256];
```

### 制御構造

```brown
// if/else
if x > 0 {
    // ...
} else {
    // ...
}

// while ループ
while condition {
    // ...
}

// for ループ
for (let i: i32 = 0; i < 10; i = i + 1) {
    // ...
}
```

### ポインタと参照

```brown
let ptr: *i32 = &x;     // ポインタ取得
let val: i32 = *ptr;    // デリファレンス
```

### 構造体

```brown
struct Point {
    x: i32,
    y: i32,
}
```

### ヒープメモリ管理

```brown
fn main() -> void {
    // ヒープにintを割り当て
    let ptr = malloc(i32);
    
    // メモリを解放
    free(ptr);
}
```

## アーキテクチャ

コンパイラは4つのステージで構成されています：

### 1. Lexer（語句解析）
`src/lexer.rs`
- 入力テキストをトークンに分割
- キーワード、識別子、リテラル、演算子を認識

### 2. Parser（構文解析）
`src/parser.rs`
- トークンのストリームからAST（抽象構文木）を構築
- 再帰下降パーサを使用

### 3. Semantic Analyzer（意味解析）
`src/semantic.rs`
- 型チェック
- スコープ管理
- 変数宣言チェック

### 4. Code Generator（コード生成）
`src/codegen.rs`
- ASTからC言語コードを生成
- 型変換、インデント管理

## 配列について

Brown言語では、C言語と同様の配列構文をサポートしています。

### 配列

```brown
// 固定サイズの配列宣言と初期化
let arr: i32[10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

// 異なる型の配列
let floats: f64[5] = [1.1, 2.2, 3.3, 4.4, 5.5];
let chars: char[256];

// ポインタから配列にアクセス
let ptr_arr: *i32 = malloc(i32);

// ポインタへのポインタ（多重ポインタ）
let ptr_ptr: **i32 = malloc(i32);
let ptr_ptr_ptr: ***i32 = malloc(i32);
```

### 配列へのアクセス

```brown
let first_elem = arr[0];
let last_elem = arr[9];
```

### ポインタ型から配列へのアクセス

```brown
// ポインタから配列の要素にアクセス
let ptr: *i32 = malloc(i32);
// Cでは: ((int*)ptr)[0]

// 多重ポインタ
let ptr_ptr: **i32 = malloc(i32);
// Cでは: (*(int**)ptr_ptr)[0]
```

### 生成されるC言語コード

```c
int arr[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
double floats[5] = {1.1, 2.2, 3.3, 4.4, 5.5};
char chars[256];

int* ptr_arr = malloc(sizeof(int));
int** ptr_ptr = malloc(sizeof(int));
int*** ptr_ptr_ptr = malloc(sizeof(int));
```

### test.brown
基本的なプログラム（関数、変数、制御構造）

```brown
fn add(x: i32, y: i32) -> i32 {
    return x + y;
}

fn main() -> void {
    let result: i32 = add(5, 3);
    let x: i32 = 10;
    
    if x < 20 {
        let y: i32 = 20;
    }
}
```

### advanced_test.brown
より複雑なプログラム（再帰関数、複数の制御構造）

```brown
fn factorial(n: i32) -> i32 {
    if n <= 1 {
        return 1;
    }
    return n * factorial(n - 1);
}

fn main() -> void {
    let fact5: i32 = factorial(5);
    let mut x: i32 = 0;
    while x < 5 {
        x = x + 1;
    }
}
```

### type_explicit.brown
複雑な型宣言のテスト

```brown
fn main() -> void {
    let x: i32 = 10;
    let ptr_int: *i32 = malloc(i32);
    let ptr_ptr: **i32 = malloc(i32);
    
    free(ptr_int);
    free(ptr_ptr);
}
```

### array_test.brown
配列の使用方法のテスト

```brown
fn main() -> void {
    let arr: i32[5] = [1, 2, 3, 4, 5];
    let flarr: f64[3] = [1.1, 2.2, 3.3];
    
    let first = arr[0];
    let second = arr[1];
}
```

### array_ptr_test.brown
配列とポインタの組み合わせ

```brown
fn main() -> void {
    // スタック上の配列
    let arr: i32[5] = [10, 20, 30, 40, 50];
    
    // ポインタと多重ポインタ
    let ptr: *i32 = malloc(i32);
    let ptr_ptr: **i32 = malloc(i32);
    let ptr_ptr_ptr: ***i32 = malloc(i32);
    
    // 配列要素へのアクセス
    let first: i32 = arr[0];
    let second: i32 = arr[1];
    
    free(ptr);
    free(ptr_ptr);
    free(ptr_ptr_ptr);
}
```

生成されるC言語コード：
```c
void main() {
    int arr[5] = {10, 20, 30, 40, 50};
    int* ptr = malloc(sizeof(int));
    int** ptr_ptr = malloc(sizeof(int));
    int*** ptr_ptr_ptr = malloc(sizeof(int));
    
    int first = arr[0];
    int second = arr[1];
    
    free(ptr);
    free(ptr_ptr);
    free(ptr_ptr_ptr);
}
```

## 生成されるC言語コード

Brown言語から生成されるC言語コード例：

**入力（Brown）:**
```brown
fn add(x: i32, y: i32) -> i32 {
    return x + y;
}

fn main() -> void {
    let result: i32 = add(5, 3);
}
```

**出力（C）:**
```c
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdbool.h>

int add(int x, int y) {
    return (x + y);
}

void main() {
    int result = add(5, 3);
}
```

## 今後の改善予定

- [ ] ポインタ演算の完全サポート
- [ ] 配列とスライスのサポート
- [ ] より詳細なエラーメッセージ
- [ ] デバッグ情報の埋め込み
- [ ] 最適化パス
- [ ] インラインアセンブリのサポート
- [ ] モジュールシステム
- [ ] 標準ライブラリ
- [ ] 型推論の改善（ポインタ型の正確な推論）
- [ ] 複合型（共用体）のサポート

## ライセンス

MIT License
