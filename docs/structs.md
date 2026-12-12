# 구조체(Struct)

구조체는 관련된 값을 이름 붙인 필드로 묶어 새로운 타입을 만드는 방법입니다. Rust에는 이름 있는 필드를 가진 일반 구조체, 필드에 이름이 없는 튜플 구조체, 필드가 없는 유닛 구조체가 있으며, `impl` 블록으로 메서드와 연관 함수를 붙일 수 있습니다. 이 장에서는 정의, 생성, 메서드, `derive`를 다룹니다.

## 구조체의 종류

| 종류 | 정의 예 | 용도 |
| --- | --- | --- |
| 일반 구조체 | `struct User { name: String, age: u32 }` | 가장 흔한 형태 |
| 튜플 구조체 | `struct Meters(f64);` | 뉴타입 패턴, 간단한 묶음 |
| 유닛 구조체 | `struct Marker;` | 데이터 없이 트레이트만 구현할 때 |

튜플 구조체는 `m.0`처럼 위치로 접근합니다. `Meters(f64)`와 `Seconds(f64)`처럼 같은 내부 타입에 서로 다른 타입 이름을 주면 단위를 혼동하는 실수를 컴파일러가 잡아 줍니다.

## 생성과 필드 접근

- 모든 필드를 지정해 `User { name, age }`처럼 생성한다.
- 변수 이름과 필드 이름이 같으면 필드 초기화 축약 문법을 쓴다.
- 일부만 바꿔 복사할 때는 구조체 갱신 문법 `..other`를 쓴다. 이때 `String` 같은 필드는 이동된다.
- 인스턴스 전체가 `mut`이어야 필드를 수정할 수 있다. 일부 필드만 가변으로 만들 수는 없다.

## 메서드와 연관 함수

`impl` 블록 안의 함수 첫 인자가 `self`이면 메서드입니다.

| 수신자 | 의미 |
| --- | --- |
| `&self` | 읽기 전용 빌림 (가장 흔함) |
| `&mut self` | 수정 가능한 빌림 |
| `self` | 소유권을 가져감 (변환, 빌더 마무리) |
| 없음 | 연관 함수. `Type::new()`처럼 호출 |

관례적으로 생성자는 `new`라는 연관 함수로 만듭니다. `impl` 블록은 여러 개로 나눌 수 있습니다.

## derive와 트레이트

`#[derive(...)]`로 자주 쓰는 트레이트 구현을 자동 생성합니다.

- `Debug`: `{:?}` 출력 지원
- `Clone`, `Copy`: 복제. `Copy`는 모든 필드가 `Copy`일 때만 가능
- `PartialEq`, `Eq`: `==` 비교
- `PartialOrd`, `Ord`: 순서 비교(필드 선언 순서대로)
- `Hash`: `HashMap` 키로 사용
- `Default`: `Type::default()` 기본값 생성

## 필드 가시성

구조체와 필드는 기본적으로 비공개입니다. 다른 모듈에서 쓰려면 `pub`을 붙입니다. 필드를 비공개로 두고 `new`로만 생성하게 하면 불변식(예: 나이는 음수 불가)을 강제할 수 있습니다.

## 흔한 함정

- `&self` 메서드 안에서 필드를 이동시키면 오류다. `clone`하거나 `&mut self`/`self`로 바꾼다.
- 구조체 안에 참조 필드를 두면 수명 표기가 필요하다. 처음에는 `String` 같은 소유 타입을 쓰는 것이 쉽다.
- `..Default::default()`로 나머지 필드를 채우면 편리하지만, 필드가 늘어날 때 기본값이 조용히 적용된다.
- `derive(PartialOrd)`는 필드 선언 순서가 비교 우선순위가 되므로 순서에 주의한다.

## 완전한 예제

```rust
#[derive(Debug, Clone, PartialEq)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    fn square(size: u32) -> Self {
        Self::new(size, size)
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn scale(&mut self, k: u32) {
        self.width *= k;
        self.height *= k;
    }
}

fn main() {
    let mut r = Rectangle::new(30, 50);
    println!("{r:?}, 넓이 = {}", r.area());
    let s = Rectangle::square(10);
    println!("포함 = {}", r.can_hold(&s));
    r.scale(2);
    println!("확대 후 = {r:#?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_is_product() {
        assert_eq!(Rectangle::new(3, 4).area(), 12);
    }

    #[test]
    fn square_has_equal_sides() {
        let s = Rectangle::square(5);
        assert_eq!(s.width, s.height);
    }

    #[test]
    fn can_hold_is_strict() {
        let big = Rectangle::new(10, 10);
        assert!(big.can_hold(&Rectangle::new(5, 5)));
        assert!(!big.can_hold(&Rectangle::new(10, 5)));
    }

    #[test]
    fn scale_mutates() {
        let mut r = Rectangle::new(1, 2);
        r.scale(3);
        assert_eq!(r, Rectangle::new(3, 6));
    }
}
```

## 튜플·유닛 구조체와 Default 예제

```rust
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(f: Feet) -> Self {
        Meters(f.0 * 0.3048)
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
struct Config {
    name: String,
    retries: u32,
    verbose: bool,
}

fn main() {
    let m: Meters = Feet(10.0).into();
    println!("{m:?}");

    let base = Config {
        name: "app".to_string(),
        ..Default::default()
    };
    let custom = Config { retries: 3, ..base.clone() };
    println!("{base:?}\n{custom:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feet_to_meters() {
        let m: Meters = Feet(100.0).into();
        assert!((m.0 - 30.48).abs() < 1e-9);
    }

    #[test]
    fn update_syntax_keeps_rest() {
        let base = Config { name: "x".into(), ..Default::default() };
        let c = Config { retries: 2, ..base.clone() };
        assert_eq!(c.name, "x");
        assert_eq!(c.retries, 2);
        assert!(!c.verbose);
    }

    #[test]
    fn newtype_ordering() {
        assert!(Meters(1.0) < Meters(2.0));
    }
}
```

### 유닛 구조체 예제

필드가 없는 유닛 구조체는 크기가 0인 타입이다. 저장할 데이터 없이 트레이트 구현만 필요할 때 쓰며, 값은 타입 이름만으로 만든다(`Logger`, `Logger {}` 아님).

```rust
trait Greeter {
    fn greet(&self, name: &str) -> String;
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Polite;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Casual;

impl Greeter for Polite {
    fn greet(&self, name: &str) -> String {
        format!("안녕하세요, {name}님.")
    }
}

impl Greeter for Casual {
    fn greet(&self, name: &str) -> String {
        format!("안녕, {name}!")
    }
}

fn welcome(greeter: &impl Greeter, name: &str) {
    println!("{}", greeter.greet(name));
}

fn main() {
    welcome(&Polite, "철수");
    welcome(&Casual, "영희");
    println!("{}", std::mem::size_of::<Polite>()); // 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_structs_select_behavior_by_type() {
        assert_eq!(Polite.greet("A"), "안녕하세요, A님.");
        assert_eq!(Casual.greet("A"), "안녕, A!");
    }

    #[test]
    fn unit_struct_has_zero_size() {
        assert_eq!(std::mem::size_of::<Polite>(), 0);
    }
}
```

`Polite`와 `Casual`은 데이터가 없지만 서로 다른 타입이므로 같은 트레이트를 다르게 구현할 수 있다. 상태가 없는 전략 객체나 표식(marker) 타입으로 자주 쓰인다.

### 메서드에서 필드 값 꺼내기

일반 구조체는 필드 이름(`self.x`), 튜플 구조체는 인덱스(`self.0`)로 접근하거나, `let` 패턴으로 구조 분해해서 꺼낸다.

```rust
struct MoveMessage {
    x: i32,
    y: i32,
}
struct WriteMessage(String); // 튜플 구조체
struct ChangeColorMessage(i32, i32, i32); // 튜플 구조체

impl MoveMessage {
    fn describe(&self) -> String {
        format!("이동: ({}, {})", self.x, self.y) // 필드 이름으로 접근
    }

    fn into_pair(self) -> (i32, i32) {
        let MoveMessage { x, y } = self; // 구조 분해
        (x, y)
    }
}

impl WriteMessage {
    fn text(&self) -> &str {
        &self.0 // 인덱스로 접근하고 String을 &str로 빌림
    }

    fn into_inner(self) -> String {
        self.0 // 소유권을 넘기며 꺼냄
    }
}

impl ChangeColorMessage {
    fn describe(&self) -> String {
        let ChangeColorMessage(r, g, b) = self; // 튜플 구조체도 구조 분해
        format!("색상 변경: rgb({r}, {g}, {b})")
    }

    fn red(&self) -> i32 {
        self.0
    }
}

fn main() {
    let m = MoveMessage { x: 10, y: 20 };
    println!("{}", m.describe());
    let (x, y) = m.into_pair();
    println!("{x}, {y}");

    let w = WriteMessage(String::from("안녕"));
    println!("{}", w.text());
    let owned: String = w.into_inner();
    println!("{owned}");

    let c = ChangeColorMessage(255, 128, 0);
    println!("{} / red={}", c.describe(), c.red());
}
```

```text
이동: (10, 20)
10, 20
안녕
안녕
색상 변경: rgb(255, 128, 0) / red=255
```

| 방법 | 일반 구조체 | 튜플 구조체 |
|---|---|---|
| 필드 접근 | `self.x` | `self.0`, `self.1` |
| 구조 분해 | `let MoveMessage { x, y } = self;` | `let ChangeColorMessage(r, g, b) = self;` |
| 일부만 | `let MoveMessage { x, .. } = self;` | `let ChangeColorMessage(r, ..) = self;` |

소유권에 유의한다.

- `&self`에서 `i32` 같은 `Copy` 타입은 `self.x`로 값이 복사된다. `String`은 `Copy`가 아니므로 `&self.0`으로 빌리거나 `self.0.clone()`을 쓴다.
- `self`를 값으로 받는 메서드(`into_inner(self)`)는 `String`도 꺼낼 수 있지만, 이후 그 구조체는 쓸 수 없다.
- `&self`에서 구조 분해하면 `r`, `g`, `b`는 각 필드의 참조가 된다. 값이 필요하면 `*r`을 쓴다.

## PowerShell에서 테스트

```powershell
rustc --edition=2024 structs.rs
.\structs.exe
rustc --edition=2024 --test structs.rs
.\structs.exe
```

## 참고 자료

- [The Rust Book - Using Structs](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Rust Book - Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)
- [Rust By Example - Structures](https://doc.rust-lang.org/rust-by-example/custom_types/structs.html)
- [std::default::Default](https://doc.rust-lang.org/std/default/trait.Default.html)
