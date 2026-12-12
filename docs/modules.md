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
| `pub(in crate::a::b)` | 지정한 조상 모듈 `crate::a::b` 안 |

부모 모듈은 자식의 비공개 항목을 볼 수 없지만, 자식은 조상의 항목을 볼 수 있습니다. 구조체는 `pub struct`여도 필드는 각각 `pub`을 붙여야 하며, 열거형은 `pub enum`이면 모든 변형이 공개됩니다.

## 경로와 use

- 절대 경로: `crate::모듈::함수`
- 상대 경로: `self::`, `super::`(부모로 이동)
- `use`로 경로를 현재 스코프에 가져온다. 함수는 부모 모듈까지, 구조체·열거형은 전체 경로로 가져오는 것이 관례이다.
- 이름 충돌은 `use ... as 별칭`으로 해결한다.
- `pub use`로 재공개(re-export)하면 내부 구조를 숨기고 깔끔한 공개 API를 만들 수 있다.
- `use std::collections::{HashMap, HashSet};`처럼 중괄호로 묶는다.
- `use a::b::{self, C};`의 `self`는 `a::b` 모듈 자체를 가리킨다. `b::함수()`와 `C`를 함께 쓸 때 편하다.
- `use a::b::*;`(글롭)은 공개 항목을 모두 가져온다. 이름 출처가 불분명해지므로 테스트 모듈이나 프렐류드에서만 쓴다.
- `use`는 함수 본문 같은 블록 안에도 쓸 수 있으며, 그 블록에서만 유효하다.
- `use`한 이름은 기본적으로 그 모듈 안에서만 보인다. 다른 모듈에 다시 보이게 하려면 `pub use`를 쓴다.

**`mod`와 `use`의 차이:** `mod`는 모듈 트리에 모듈을 **선언**하고(파일이면 로드도 한다), `use`는 이미 있는 경로에 짧은 **이름을 붙일 뿐**이다. `use`만으로는 파일이 컴파일되지 않는다.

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

워크스페이스는 여러 패키지가 하나의 `Cargo.lock`과 `target` 디렉터리를 공유합니다.

```toml
# 루트 Cargo.toml
[workspace]
members = ["app", "my_core"]
resolver = "2"

# app/Cargo.toml
[dependencies]
my_core = { path = "../my_core" }
```

`app`에서는 `use my_core::...`처럼 경로 의존 크레이트를 이름으로 가져옵니다. 루트에서 `cargo test --workspace`로 전체를 테스트합니다.

## 라이브러리와 바이너리 함께 쓰기

패키지에 `src/lib.rs`와 `src/main.rs`가 모두 있으면 같은 이름의 라이브러리 크레이트와 바이너리 크레이트가 만들어집니다. 핵심 로직은 `lib.rs`에 두고 `main.rs`는 얇게 유지하면 통합 테스트와 재사용이 쉬워집니다.

```text
my_app/
├── Cargo.toml
├── src/
│   ├── lib.rs      // pub mod parser; pub fn run() { ... }
│   ├── main.rs     // use my_app::run; fn main() { run() }
│   └── parser.rs
└── tests/
    └── cli.rs      // 통합 테스트: use my_app::parser;
```

`main.rs`와 `tests/`는 라이브러리를 **외부 크레이트처럼** 패키지 이름(`my_app`)으로 가져오므로 `pub`인 항목만 쓸 수 있습니다. 반면 `lib.rs` 내부의 `#[cfg(test)]` 단위 테스트는 비공개 항목도 볼 수 있습니다.

## 흔한 함정

- `mod x;`를 여러 파일에서 중복 선언하면 서로 다른 모듈이 되어 혼란스럽다. 선언은 부모에서 한 번만 한다.
- 함수가 `pub`이어도 그것을 포함한 모듈이 비공개면 외부에서 접근할 수 없다.
- 구조체 필드에 `pub`을 빠뜨려 외부에서 생성 못 하는 경우가 많다. 생성자 함수를 제공한다.
- 순환 의존이 필요해 보이면 공통 타입을 별도 모듈로 분리한다.
- `use` 안에서 `super::*`는 테스트 모듈에서만 쓰는 것이 좋다.
- `use`만 쓰고 `mod` 선언을 빠뜨리면 "unresolved import" 오류가 난다. 새 파일은 반드시 부모에서 `mod 이름;`으로 연결한다.
- `pub use`로 내보낸 이름을 나중에 바꾸면 외부 코드가 깨진다. 공개 API는 재공개 경로까지 포함해 안정적으로 유지한다.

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

## use 문 패턴 예제

중괄호, `self`, `as`, 글롭, 블록 안의 `use`를 한 번에 확인합니다.

```rust
use std::collections::HashMap as Map;
use std::fmt::{self, Display};

mod geometry {
    pub mod shapes {
        #[derive(Debug)]
        pub struct Point {
            pub x: f64,
            pub y: f64,
        }

        pub fn origin() -> Point {
            Point { x: 0.0, y: 0.0 }
        }

        pub fn distance(a: &Point, b: &Point) -> f64 {
            ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
        }
    }

    pub mod units {
        pub const CM_PER_M: f64 = 100.0;
        pub const MM_PER_M: f64 = 1000.0;
    }
}

use geometry::shapes::{self, Point}; // self: shapes 모듈, Point: 타입
use geometry::units::CM_PER_M as CM; // 별칭

impl Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn millimeters(m: f64) -> f64 {
    use geometry::units::*; // 이 함수 안에서만 유효한 글롭 import
    m * MM_PER_M
}

fn main() {
    let a = Point { x: 3.0, y: 4.0 };
    let o = shapes::origin();
    println!("{a} 까지 거리 = {}", shapes::distance(&o, &a));

    let mut lengths: Map<&str, f64> = Map::new();
    lengths.insert("책상", 1.2);
    println!("책상 = {}cm = {}mm", lengths["책상"] * CM, millimeters(lengths["책상"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_pythagorean() {
        let a = Point { x: 3.0, y: 4.0 };
        assert!((shapes::distance(&shapes::origin(), &a) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn block_scoped_glob_works() {
        assert_eq!(millimeters(2.0), 2000.0);
    }
}
```

## 구조체 필드와 가시성 예제

필드를 비공개로 두고 생성자·접근자 메서드만 공개하면 불변 조건(예: 잔액은 직접 바꿀 수 없다)을 지킬 수 있습니다. `pub(super)`와 `pub(in 경로)`로 공개 범위를 더 좁히는 예도 함께 봅니다.

```rust
mod account {
    pub struct Account {
        pub owner: String, // 공개 필드
        balance: i64,      // 비공개 필드
    }

    impl Account {
        pub fn new(owner: &str) -> Self {
            Account { owner: owner.to_string(), balance: 0 }
        }

        pub fn deposit(&mut self, amount: i64) {
            self.balance += amount;
        }

        pub fn balance(&self) -> i64 {
            self.balance
        }
    }

    // pub enum은 모든 변형이 자동으로 공개된다
    pub enum Status {
        Active,
        Closed,
    }

    // 부모(여기서는 크레이트 루트)에서만 호출 가능
    pub(super) fn audit(a: &Account) -> String {
        format!("{}:{}", a.owner, a.balance)
    }

    pub mod internal {
        // account 모듈 안에서만 호출 가능
        pub(in crate::account) fn secret() -> u8 {
            42
        }

        pub fn reveal() -> u8 {
            secret()
        }
    }

    pub fn check() -> u8 {
        internal::secret()
    }
}

use account::{Account, Status};

fn main() {
    let mut a = Account::new("kim");
    a.deposit(100);
    println!("{} / {}", a.owner, a.balance());
    // println!("{}", a.balance);          // 오류: 비공개 필드
    // let b = Account { owner: "x".into(), balance: 1 }; // 오류: 비공개 필드가 있어 직접 생성 불가
    println!("{}", account::audit(&a));
    println!("{} {}", account::internal::reveal(), account::check());
    // account::internal::secret();        // 오류: account 밖에서는 호출 불가

    let status = if a.balance() > 0 { Status::Active } else { Status::Closed };
    match status {
        Status::Active => println!("활성"),
        Status::Closed => println!("종료"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balance_changes_only_through_methods() {
        let mut a = Account::new("lee");
        a.deposit(30);
        a.deposit(20);
        assert_eq!(a.balance(), 50);
    }

    #[test]
    fn restricted_visibility_is_callable_from_allowed_scope() {
        assert_eq!(account::audit(&Account::new("x")), "x:0");
        assert_eq!(account::check(), 42);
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
