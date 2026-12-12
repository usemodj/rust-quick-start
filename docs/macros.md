# 매크로

매크로(macro)는 **코드를 생성하는 코드**입니다. 함수는 값을 받아 값을 돌려주지만, 매크로는 컴파일 직전에 코드 조각을 받아 다른 코드 조각으로 바꿉니다. 지금까지 쓴 `println!`, `vec!`, `assert_eq!`, `format!`이 모두 매크로입니다.

- 매크로가 필요한 이유와 함수와의 차이
- 선언적 매크로 `macro_rules!`
- 프래그먼트 지정자
- 반복 패턴
- 재귀 매크로
- 위생성(hygiene)
- 실전 예제: `hashmap!`, 구조체 생성기, 간단한 테스트 생성기
- 절차적 매크로: derive, 속성, 함수형
- 매크로 디버깅
- 매크로를 쓰지 말아야 할 때와 흔한 컴파일 에러

## 매크로가 필요한 이유

함수로는 할 수 없지만 매크로로는 할 수 있는 일이 있습니다.

| 구분 | 함수 | 매크로 |
| --- | --- | --- |
| 인자 개수 | 고정 | 가변 (`println!("{} {}", a, b)`) |
| 인자 종류 | 값(타입 있는 식) | 토큰 조각(식, 타입, 식별자, 문 등) |
| 실행 시점 | 런타임 | 컴파일 시 코드로 전개 |
| 호출 표기 | `name(args)` | `name!(args)`, `name![args]`, `name!{args}` |
| 새 코드 생성 | 불가 | 함수·구조체·`impl`까지 생성 가능 |
| 디버깅 | 쉬움 | 어려움 |

Rust에는 두 종류가 있습니다.

1. **선언적 매크로**: `macro_rules!`로 패턴 매칭 규칙을 작성합니다.
2. **절차적 매크로**: 별도 크레이트에서 Rust 코드로 토큰을 직접 가공합니다(derive, 속성, 함수형).

## 선언적 매크로

`macro_rules!`는 `match`와 닮았습니다. 입력 토큰을 **패턴**과 비교해 첫 번째로 맞는 갈래의 **본문**으로 치환합니다.

```rust
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

fn main() {
    println!("{}", square!(4));
    println!("{}", square!(2 + 3)); // 25: 식으로 묶여서 전개되므로 안전
}
```

`$x:expr`은 "식 하나를 `$x`라는 이름으로 받는다"는 뜻입니다. `expr`로 받은 식은 하나의 단위로 취급되므로 `2 + 3 * 2 + 3`처럼 풀리지 않고 `(2 + 3) * (2 + 3)`처럼 동작합니다. C 전처리기의 매크로와 가장 크게 다른 점입니다.

갈래를 여러 개 두고 `;`로 구분할 수 있습니다.

```rust
macro_rules! greet {
    () => {
        println!("안녕하세요!")
    };
    ($name:expr) => {
        println!("안녕하세요, {}!", $name)
    };
    ($greeting:expr, $name:expr) => {
        println!("{}, {}!", $greeting, $name)
    };
}

fn main() {
    greet!();
    greet!("Rust");
    greet!("반갑습니다", "여러분");
}
```

호출 괄호는 `()`, `[]`, `{}` 아무거나 쓸 수 있으며 의미는 같습니다(관례: `vec![]`는 대괄호, 나머지는 소괄호).

## 프래그먼트 지정자

`$이름:종류`에서 종류가 어떤 토큰 조각을 받을지 정합니다.

| 지정자 | 받는 것 | 예 |
| --- | --- | --- |
| `expr` | 식 | `1 + 2`, `foo()` |
| `ident` | 식별자 | `name`, `Point` |
| `ty` | 타입 | `i32`, `Vec<String>` |
| `pat` | 패턴 | `Some(x)`, `1..=5` |
| `stmt` | 문 | `let x = 1` |
| `block` | 블록 | `{ ... }` |
| `item` | 아이템(함수, 구조체 등) | `fn f() {}` |
| `path` | 경로 | `std::vec::Vec` |
| `tt` | 토큰 트리 하나 | 거의 모든 것 |
| `literal` | 리터럴 | `42`, `"hi"` |
| `lifetime` | 라이프타임 | `'a` |
| `vis` | 가시성 | `pub`, `pub(crate)` |
| `meta` | 속성 내용 | `derive(Debug)` |

`ident`를 쓰면 이름을 받아 새 함수나 변수를 만들 수 있습니다.

```rust
macro_rules! make_getter {
    ($name:ident, $ret:ty, $value:expr) => {
        fn $name() -> $ret {
            $value
        }
    };
}

make_getter!(answer, i32, 42);
make_getter!(title, &'static str, "Rust 매크로");

fn main() {
    println!("{} {}", answer(), title());
}
```

## 반복 패턴

`$( ... ) 구분자 반복횟수` 형식으로 같은 모양을 여러 번 받습니다. 반복 횟수는 `*`(0번 이상), `+`(1번 이상), `?`(0번 또는 1번)입니다.

```rust
macro_rules! my_vec {
    () => { Vec::new() };
    ($($x:expr),+ $(,)?) => {{
        let mut v = Vec::new();
        $( v.push($x); )+
        v
    }};
}

fn main() {
    let a: Vec<i32> = my_vec![];
    let b = my_vec![1, 2, 3];
    let c = my_vec![10, 20, 30,]; // 끝 쉼표 허용
    println!("{a:?} {b:?} {c:?}");
}
```

- `$($x:expr),+`는 쉼표로 구분된 식을 1개 이상 받는다는 뜻입니다.
- 본문에서 `$( ... )+`는 받은 개수만큼 안쪽을 반복합니다.
- 본문의 바깥 `{{ ... }}`는 바깥 `{}`가 매크로 구분자이고 안쪽 `{}`가 블록이라서 필요합니다. 여러 문장을 하나의 식으로 만들 때 씁니다.
- `$(,)?`는 마지막 쉼표를 선택적으로 허용합니다.

### 여러 변수를 함께 반복

```rust
macro_rules! make_struct {
    ($name:ident { $($field:ident : $ty:ty),* $(,)? }) => {
        #[derive(Debug, Default)]
        struct $name {
            $( $field: $ty, )*
        }

        impl $name {
            fn field_names() -> &'static [&'static str] {
                &[ $( stringify!($field) ),* ]
            }
        }
    };
}

make_struct!(User {
    id: u32,
    name: String,
    active: bool,
});

fn main() {
    let u = User { id: 1, name: "kim".into(), ..Default::default() };
    println!("{u:?}");
    println!("{:?}", User::field_names());
}
```

`stringify!`는 토큰을 문자열 리터럴로 바꿉니다. 이처럼 매크로는 **타입 정의와 `impl`을 한 번에 생성**할 수 있습니다.

## 재귀 매크로

매크로가 자기 자신을 호출해 목록을 하나씩 처리할 수 있습니다.

```rust
macro_rules! max {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = max!($($rest),+);
        if a > b { a } else { b }
    }};
}

macro_rules! count {
    () => { 0usize };
    ($head:tt $($tail:tt)*) => { 1usize + count!($($tail)*) };
}

fn main() {
    println!("{}", max!(3, 9, 4, 7));
    println!("{}", count!(a b c d e));
}
```

재귀 깊이에는 한계(기본 128)가 있어 아주 긴 입력에서는 `#![recursion_limit = "256"]`이 필요할 수 있습니다.

## 위생성

Rust의 `macro_rules!`는 **부분적으로 위생적(hygienic)** 입니다. 매크로 안에서 `let`으로 만든 지역 변수는 호출한 쪽 변수와 이름이 겹쳐도 충돌하지 않습니다.

```rust
macro_rules! using_a {
    ($e:expr) => {{
        let a = 42;
        $e + a
    }};
}

fn main() {
    let a = 1;
    println!("{}", using_a!(a * 2)); // 호출부의 a(=1)를 쓰므로 2 + 42 = 44
}
```

반대로 **매크로 밖의 이름을 매크로가 마음대로 볼 수는 없습니다.** 호출한 쪽의 변수를 쓰려면 `ident`로 이름을 받아야 합니다.

```rust
fn main() {
    macro_rules! double_it {
        ($v:ident) => { $v * 2 };
    }
    let n = 21;
    println!("{}", double_it!(n));
}
```

아래처럼 매크로 본문에서 호출부의 변수 `n`을 직접 쓰면 컴파일 에러입니다.

```rust,ignore
macro_rules! bad {
    () => { n * 2 };
}

fn main() {
    let n = 21;
    println!("{}", bad!()); // 에러: cannot find value `n` in this scope
}
```

아이템(함수·구조체 이름 등)은 위생성이 적용되지 않으므로 `make_getter!`처럼 이름을 만들 수 있습니다.

## 실전 예제

### hashmap! 매크로

표준 라이브러리에는 `vec!`는 있지만 맵 리터럴은 없습니다. 직접 만들어 봅시다.

```rust
use std::collections::HashMap;

macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = HashMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}

fn main() {
    let scores = hashmap! {
        "alice" => 90,
        "bob" => 75,
    };
    let mut keys: Vec<_> = scores.keys().collect();
    keys.sort();
    println!("{keys:?} {}", scores["alice"]);

    let empty: HashMap<String, i32> = hashmap! {};
    println!("{}", empty.len());
}
```

패턴에 `=>`처럼 임의의 구분 토큰을 넣어 **나만의 문법**을 만들 수 있다는 점이 핵심입니다. 단, `expr` 뒤에는 `=>`, `,`, `;`만 올 수 있다는 제약이 있습니다(후속 토큰 규칙).

### 반복되는 테스트를 한 번에 만들기

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

macro_rules! add_tests {
    ($($name:ident: ($a:expr, $b:expr) => $expected:expr,)*) => {
        #[cfg(test)]
        mod generated {
            use super::*;
            $(
                #[test]
                fn $name() {
                    assert_eq!(add($a, $b), $expected);
                }
            )*
        }
    };
}

add_tests! {
    zero: (0, 0) => 0,
    positive: (2, 3) => 5,
    negative: (-2, -3) => -5,
}

fn main() {
    println!("{}", add(1, 2));
}
```

`cargo test`를 실행하면 `generated::zero`, `generated::positive`, `generated::negative` 세 테스트가 만들어집니다.

### enum과 문자열 변환을 함께 생성

```rust
macro_rules! string_enum {
    ($name:ident { $($variant:ident => $text:expr),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        enum $name {
            $($variant),+
        }

        impl $name {
            fn as_str(&self) -> &'static str {
                match self {
                    $( $name::$variant => $text ),+
                }
            }

            fn parse(s: &str) -> Option<Self> {
                match s {
                    $( $text => Some($name::$variant), )+
                    _ => None,
                }
            }
        }
    };
}

string_enum!(Level {
    Debug => "debug",
    Info => "info",
    Error => "error",
});

fn main() {
    let l = Level::parse("info").unwrap();
    println!("{:?} {}", l, l.as_str());
    println!("{:?}", Level::parse("warn"));
}
```

변형을 하나 추가하면 `as_str`과 `parse`가 자동으로 함께 갱신되므로 두 곳이 어긋나는 실수가 사라집니다.

## 절차적 매크로

선언적 매크로로 부족할 때 Rust 코드로 토큰 스트림을 직접 변환하는 절차적 매크로를 씁니다. **반드시 별도의 `proc-macro` 크레이트**여야 합니다.

| 종류 | 사용 형태 | 예 |
| --- | --- | --- |
| derive 매크로 | `#[derive(MyTrait)]` | `serde::Serialize`, `Debug` |
| 속성 매크로 | `#[my_attr(...)]` | `#[tokio::main]`, `#[get("/")]` |
| 함수형 매크로 | `my_macro!(...)` | `sqlx::query!` |

### 만드는 방법 (개요)

`Cargo.toml`에서 매크로 크레이트임을 선언하고 `syn`(구문 분석)과 `quote`(코드 생성)를 사용하는 것이 표준입니다.

```toml
[lib]
proc-macro = true

[dependencies]
syn = "2"
quote = "1"
proc-macro2 = "1"
```

```rust,ignore
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Hello)]
pub fn derive_hello(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let name = &ast.ident;

    let expanded = quote! {
        impl #name {
            pub fn hello() -> &'static str {
                stringify!(#name)
            }
        }
    };
    expanded.into()
}
```

사용하는 쪽에서는 다음과 같이 씁니다.

```rust,ignore
use my_macros::Hello;

#[derive(Hello)]
struct Pancakes;

fn main() {
    println!("{}", Pancakes::hello()); // "Pancakes"
}
```

절차적 매크로는 입력을 구문 트리로 분석해 자유롭게 코드를 만들 수 있고, 오류 위치를 정확히 가리키는 컴파일 에러도 만들 수 있습니다. 대신 별도 크레이트와 컴파일 시간이 필요합니다. 처음에는 `macro_rules!`로 충분한지 먼저 판단하세요.

## 매크로 디버깅

매크로가 어떻게 전개되는지 보는 방법입니다.

```powershell
cargo install cargo-expand
cargo expand
```

`cargo expand`는 nightly 컴파일러가 필요하며 매크로가 모두 전개된 코드를 보여 줍니다. 그 밖의 도구는 다음과 같습니다.

- `stringify!(...)`: 토큰을 문자열로 확인합니다.
- `compile_error!("메시지")`: 잘못된 입력에 사용자 정의 컴파일 에러를 냅니다.
- `trace_macros!`, `log_syntax!`: nightly 전용 추적 도구입니다.

```rust,ignore
macro_rules! only_ints {
    (i32) => { "정수" };
    ($other:ty) => {
        compile_error!("i32만 지원합니다")
    };
}

fn main() {
    let _ = only_ints!(f64); // 컴파일 에러: i32만 지원합니다
}
```

## 매크로를 쓰지 말아야 할 때

1. **함수나 제네릭으로 되는 일**: 함수가 더 읽기 쉽고 오류 메시지도 좋습니다.
2. **일회성 중복 제거**: 두세 줄 반복은 매크로보다 그냥 두는 편이 낫습니다.
3. **팀원이 읽기 어려운 문법**: 새 문법을 만들면 학습 비용이 생깁니다.

매크로가 좋은 경우는 **가변 인자**, **같은 모양의 아이템(구조체, `impl`, 테스트) 대량 생성**, **컴파일 타임 검증**, **문법 축약(DSL)** 입니다.

### 매크로 공개와 모듈

```rust
mod util {
    #[macro_export]
    macro_rules! twice {
        ($e:expr) => { $e * 2 };
    }
}

fn main() {
    println!("{}", twice!(21)); // #[macro_export]는 크레이트 루트에 공개
}
```

- 같은 파일에서는 **정의가 사용보다 앞에** 있어야 합니다(텍스트 순서).
- 다른 모듈·크레이트에서 쓰려면 `#[macro_export]`를 붙이고, 외부에서는 `use 크레이트::twice;`로 가져옵니다.
- 매크로 안에서는 `$crate::`로 자기 크레이트 경로를 가리켜야 이름 충돌이 없습니다.

## 흔한 컴파일 에러

| 에러 | 원인 | 해결 |
| --- | --- | --- |
| no rules expected the token | 호출한 토큰이 어떤 패턴과도 맞지 않음 | 패턴과 호출 형태를 비교, 쉼표·구분자 확인 |
| cannot find macro `x` in this scope | 정의가 사용보다 뒤, 또는 `#[macro_export]` 누락 | 정의를 위로 옮기거나 export |
| local ambiguity when calling macro | 반복 패턴이 모호함 | 구분 토큰을 넣거나 패턴 재배치 |
| `$x:expr` is followed by `foo` | 후속 토큰 규칙 위반 | `expr` 뒤에는 `=>`, `,`, `;`만 사용 |
| variable `x` is still repeating at this depth | 반복 변수를 `$( )`  밖에서 사용 | 반복 블록 안으로 옮김 |
| recursion limit reached | 재귀 깊이 초과 | `#![recursion_limit]` 증가 또는 반복식으로 재구성 |

```rust,ignore
macro_rules! add {
    ($a:expr, $b:expr) => { $a + $b };
}

fn main() {
    println!("{}", add!(1, 2, 3)); // 에러: no rules expected the token `,`
}
```

팁:

- 패턴은 **구체적인 것을 먼저**, 포괄적인 것을 나중에 둡니다(`match`와 같음).
- 표현식 매크로 본문은 `{{ ... }}`로 감싸 지역 변수를 안전하게 씁니다.
- 매크로 인자는 한 번만 평가되도록 `let`에 담아 쓰는 습관을 들입니다(`$x`를 두 번 쓰면 부수 효과가 두 번 일어남).

```rust
macro_rules! show_twice {
    ($e:expr) => {{
        let v = $e;          // 한 번만 평가
        println!("{v} {v}");
    }};
}

fn main() {
    let mut n = 0;
    show_twice!({ n += 1; n });
}
```

## 참고 자료

- [The Rust Book: Macros](https://doc.rust-lang.org/book/ch20-05-macros.html)
- [The Little Book of Rust Macros](https://veykril.github.io/tlborm/)
- [Rust Reference: Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html)
- [Rust Reference: Procedural Macros](https://doc.rust-lang.org/reference/procedural-macros.html)
