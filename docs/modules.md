# 모듈과 패키지 관리

모듈(module)은 코드를 이름 공간으로 나누고 공개 범위를 제어하는 도구입니다. 여기에 패키지(package)와 크레이트(crate)를 더해 Rust 프로젝트가 구성됩니다. 이 장에서는 `mod`, `pub`, `use`의 동작, 여러 파일로 나누는 방법, Cargo 패키지 관리를 다룹니다.

## 용어 정리

| 용어 | 의미 |
| --- | --- |
| 패키지 | `Cargo.toml`이 있는 단위. 빌드·테스트·공유 대상 |
| 크레이트 | 컴파일 단위. 바이너리 또는 라이브러리 |
| 모듈 | 크레이트 내부의 이름 공간 |
| 경로(path) | 항목을 가리키는 이름. `crate::a::b` |

패키지는 라이브러리 크레이트를 최대 하나, 바이너리 크레이트를 여러 개 가질 수 있습니다. 크레이트 루트는 `src/main.rs` 또는 `src/lib.rs`입니다.

## 인라인 모듈과 가시성

`mod name { ... }`로 모듈을 정의합니다. 모듈의 모든 항목은 **기본적으로 비공개**이며, 외부에서 접근하려면 `pub`이 필요합니다.

| 가시성 | 범위 |
| --- | --- |
| (없음) | 해당 모듈과 그 자손 모듈 |
| `pub` | 어디서나 |
| `pub(crate)` | 같은 크레이트 안 |
| `pub(super)` | 부모 모듈 |

부모 모듈은 자식의 비공개 항목을 볼 수 없지만, 자식은 조상의 항목을 볼 수 있습니다. 구조체는 `pub struct`여도 필드는 각각 `pub`을 붙여야 하며, 열거형은 `pub enum`이면 모든 변형이 공개됩니다.

## 경로와 use

- 절대 경로: `crate::모듈::함수`
- 상대 경로: `self::`, `super::`(부모로 이동)
- `use`로 경로를 현재 스코프에 가져온다. 함수는 부모 모듈까지, 구조체·열거형은 전체 경로로 가져오는 것이 관례이다.
- 이름 충돌은 `use ... as 별칭`으로 해결한다.
- `pub use`로 재공개(re-export)하면 내부 구조를 숨기고 깔끔한 공개 API를 만들 수 있다.
- `use std::collections::{HashMap, HashSet};`처럼 중괄호로 묶는다.

## 여러 파일로 나누기

`mod garden;`처럼 본문 없이 선언하면 컴파일러가 해당 파일을 찾아 모듈 내용으로 로드합니다. 파일 위치는 다음 규칙을 따릅니다.

```text
my_app/
├── Cargo.toml
└── src/
    ├── main.rs          // mod garden; mod utils;
    ├── garden.rs        // mod garden의 내용
    ├── garden/
    │   └── vegetables.rs  // garden.rs 안의 mod vegetables;
    └── utils/
        └── mod.rs       // 구식 방식. garden.rs 방식을 권장
```

크레이트 루트에서 `mod garden;`을 선언하면 `src/garden.rs`(또는 `src/garden/mod.rs`)를 읽습니다. `garden.rs`에서 `pub mod vegetables;`를 선언하면 `src/garden/vegetables.rs`를 읽습니다. 모듈 선언은 **한 번만** 하며, 다른 곳에서는 `use`로 가져옵니다.

```rust,ignore
// src/main.rs
mod garden;
use crate::garden::vegetables::Asparagus;

fn main() {
    let plant = Asparagus {};
    println!("{plant:?}");
}

// src/garden.rs
pub mod vegetables;

// src/garden/vegetables.rs
#[derive(Debug)]
pub struct Asparagus {}
```

## Cargo 패키지 관리

`Cargo.toml`의 `[dependencies]`에 외부 크레이트를 적습니다.

```toml
[package]
name = "my_app"
version = "0.1.0"
edition = "2024"

[dependencies]
rand = "0.8"

[dev-dependencies]
pretty_assertions = "1"
```

자주 쓰는 명령은 다음과 같습니다.

```text
cargo new my_app          새 바이너리 패키지 생성
cargo new my_lib --lib    새 라이브러리 패키지 생성
cargo build               빌드 (--release 로 최적화)
cargo run                 빌드 후 실행
cargo test                테스트 실행
cargo add rand            의존성 추가
cargo doc --open          문서 생성 및 열기
```

`Cargo.lock`은 정확한 버전을 고정합니다. 애플리케이션은 커밋하고, 라이브러리는 선택입니다. 여러 패키지를 묶으려면 워크스페이스(`[workspace]`)를 사용합니다.

## 흔한 함정

- `mod x;`를 여러 파일에서 중복 선언하면 서로 다른 모듈이 되어 혼란스럽다. 선언은 부모에서 한 번만 한다.
- 함수가 `pub`이어도 그것을 포함한 모듈이 비공개면 외부에서 접근할 수 없다.
- 구조체 필드에 `pub`을 빠뜨려 외부에서 생성 못 하는 경우가 많다. 생성자 함수를 제공한다.
- 순환 의존이 필요해 보이면 공통 타입을 별도 모듈로 분리한다.
- `use` 안에서 `super::*`는 테스트 모듈에서만 쓰는 것이 좋다.

## 완전한 예제

한 파일 안에서 인라인 `mod`로 모듈 구조를 구성하는 예제입니다.

```rust
mod shapes {
    pub mod circle {
        pub fn area(r: f64) -> f64 {
            super::PI_APPROX * r * r
        }
    }

    pub mod rect {
        pub fn area(w: f64, h: f64) -> f64 {
            w * h
        }
    }

    const PI_APPROX: f64 = 3.14;

    pub struct Counter {
        count: u32,
    }

    impl Counter {
        pub fn new() -> Self {
            Counter { count: 0 }
        }

        pub fn hit(&mut self) -> u32 {
            self.count += 1;
            self.count
        }
    }

    pub(crate) fn describe() -> &'static str {
        "shapes 모듈"
    }
}

use shapes::circle;
use shapes::rect as rectangle;

fn main() {
    println!("원 = {}", circle::area(2.0));
    println!("사각형 = {}", rectangle::area(2.0, 3.0));
    let mut c = shapes::Counter::new();
    c.hit();
    println!("카운트 = {}", c.hit());
    println!("{}", shapes::describe());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_area_uses_private_const() {
        assert!((circle::area(1.0) - 3.14).abs() < 1e-9);
    }

    #[test]
    fn rect_area() {
        assert_eq!(rectangle::area(2.0, 5.0), 10.0);
    }

    #[test]
    fn counter_increments() {
        let mut c = shapes::Counter::new();
        assert_eq!(c.hit(), 1);
        assert_eq!(c.hit(), 2);
    }
}
```

## 재공개와 super 예제

```rust
mod network {
    mod protocol {
        pub fn version() -> u32 {
            2
        }
    }

    pub mod client {
        pub fn connect() -> String {
            format!("v{} 연결", super::protocol::version())
        }
    }

    pub use self::client::connect;
}

mod prelude {
    pub use crate::network::connect;
}

use prelude::*;

fn main() {
    println!("{}", connect());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reexport_reaches_function() {
        assert_eq!(connect(), "v2 연결");
    }

    #[test]
    fn full_path_is_equivalent() {
        assert_eq!(network::client::connect(), connect());
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 modules.rs
.\modules.exe
rustc --edition=2024 --test modules.rs
.\modules.exe
```

## 참고 자료

- [The Rust Book - Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [The Rust Book - Separating Modules into Different Files](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html)
- [Rust By Example - Modules](https://doc.rust-lang.org/rust-by-example/mod.html)
- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [crates.io](https://crates.io/)
