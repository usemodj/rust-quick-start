# 트레이트(Trait)

트레이트는 **타입이 가져야 하는 공통 동작(메서드)의 집합**을 정의하는 기능입니다. 다른 언어의 인터페이스와 비슷하지만 기본 구현, 연관 타입, 블랭킷 구현 등 더 풍부한 기능을 제공합니다. 이 장에서는 트레이트 정의와 구현, 트레이트 바운드와 `where` 절, 자주 쓰는 표준 트레이트(`Display`, `PartialEq`, `Default`, `From`), 그리고 트레이트 객체 `dyn Trait`를 다룹니다.

## 트레이트 정의와 구현

`trait` 키워드로 메서드 시그니처를 선언하고, `impl Trait for Type`으로 각 타입에 구현합니다. 시그니처 뒤에 본문을 쓰면 **기본 구현**이 되며, 구현하는 쪽은 재정의(override)하거나 그대로 쓸 수 있습니다.

```rust,ignore
trait Summary {
    fn author(&self) -> String;                 // 반드시 구현
    fn summarize(&self) -> String {             // 기본 구현
        format!("{}의 글", self.author())
    }
}
```

**고아 규칙(orphan rule)**: 트레이트나 타입 중 **적어도 하나가 내 크레이트 소속**이어야 구현할 수 있습니다. 그래서 외부 타입 `Vec<T>`에 외부 트레이트 `Display`를 구현할 수 없습니다(뉴타입 패턴으로 우회).

## 트레이트 바운드와 where 절

제네릭 타입이 특정 트레이트를 구현해야 한다고 제한하는 것이 트레이트 바운드입니다.

| 문법 | 설명 |
| --- | --- |
| `fn f<T: Summary>(x: &T)` | 바운드 문법 |
| `fn f(x: &impl Summary)` | `impl Trait` 인자 (간단한 경우) |
| `fn f<T: A + B>(x: T)` | 여러 트레이트 |
| `fn f<T, U>(x: T, y: U) where T: A, U: B` | 길 때 `where` 절 |
| `fn f() -> impl Summary` | 반환 타입에 쓰기 (구체 타입은 하나여야 함) |

`impl Trait`을 반환 타입에 쓰면 호출자에게 구체 타입을 숨길 수 있지만, 분기에 따라 서로 다른 타입을 반환할 수는 없습니다. 그럴 때는 `Box<dyn Trait>`를 씁니다.

## 표준 트레이트

| 트레이트 | 역할 | 자주 쓰는 방법 |
| --- | --- | --- |
| `Display` | 사용자용 문자열 출력(`{}`) | 직접 `impl`, `to_string()` 자동 제공 |
| `Debug` | 디버그 출력(`{:?}`) | `#[derive(Debug)]` |
| `PartialEq`, `Eq` | `==` 비교 | `#[derive(PartialEq, Eq)]` |
| `PartialOrd`, `Ord` | 순서 비교 | `#[derive(PartialOrd, Ord)]` |
| `Clone`, `Copy` | 복제 / 비트 복사 | `#[derive(Clone, Copy)]` |
| `Default` | 기본값 | `#[derive(Default)]`, `..Default::default()` |
| `From`, `Into` | 타입 변환 | `From`만 구현하면 `Into` 자동 제공 |

`From<A> for B`를 구현하면 `B::from(a)`와 `let b: B = a.into()`를 모두 쓸 수 있고, `?` 연산자가 오류 타입을 변환할 때도 `From`이 사용됩니다.

## 트레이트 객체 dyn Trait

제네릭은 컴파일 시점에 타입이 하나로 정해집니다. 서로 다른 타입을 한 컬렉션에 담으려면 `Box<dyn Trait>`나 `&dyn Trait`처럼 **트레이트 객체**를 씁니다. 호출은 vtable을 거치는 동적 디스패치로 이루어집니다. 자세한 비교와 객체 안전성은 23장에서 다룹니다.

- 제네릭(`T: Trait`): 정적 디스패치, 빠르고 단형성화됨, 타입이 하나로 고정
- `dyn Trait`: 동적 디스패치, 이종 컬렉션 가능, 약간의 간접 호출 비용

## 흔한 실수

- 트레이트 메서드를 호출하려면 **트레이트가 스코프에 있어야** 합니다(`use`).
- 두 트레이트가 같은 이름의 메서드를 가지면 `Trait::method(&x)` 또는 `<Type as Trait>::method(&x)`로 구분합니다.
- 고아 규칙을 어기는 구현은 컴파일 오류가 납니다.
- `derive(PartialEq)`는 모든 필드가 `PartialEq`여야 합니다.

## 완전한 예제

`Summary` 트레이트(기본 구현 포함), 바운드를 사용한 함수, `Display`/`From`/`Default`를 모두 사용합니다.

```rust
use std::fmt;

trait Summary {
    fn author(&self) -> String;

    fn summarize(&self) -> String {
        format!("{}의 글", self.author())
    }
}

struct Post {
    writer: String,
    title: String,
}

struct Tweet {
    user: String,
    text: String,
}

impl Summary for Post {
    fn author(&self) -> String {
        self.writer.clone()
    }
    fn summarize(&self) -> String {
        format!("{} - {}", self.title, self.author())
    }
}

impl Summary for Tweet {
    fn author(&self) -> String {
        format!("@{}", self.user)
    }
}

fn notify(item: &impl Summary) -> String {
    format!("속보! {}", item.summarize())
}

fn longest_summary<T, U>(a: &T, b: &U) -> String
where
    T: Summary,
    U: Summary,
{
    let (x, y) = (a.summarize(), b.summarize());
    if x.chars().count() >= y.chars().count() { x } else { y }
}

#[derive(Debug, Default, PartialEq, Clone)]
struct Celsius(f64);

#[derive(Debug, PartialEq)]
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}

fn main() {
    let p = Post { writer: "철수".into(), title: "트레이트".into() };
    let t = Tweet { user: "rust".into(), text: "안녕".into() };
    println!("{}", notify(&p));
    println!("{}", notify(&t));
    println!("{}", longest_summary(&p, &t));
    println!("{}", t.text);

    let f: Fahrenheit = Celsius(100.0).into();
    println!("{} -> {:?} / 기본값 {}", Celsius(100.0), f, Celsius::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_method_is_used() {
        let t = Tweet { user: "a".into(), text: String::new() };
        assert_eq!(t.summarize(), "@a의 글");
    }

    #[test]
    fn overridden_method_is_used() {
        let p = Post { writer: "w".into(), title: "T".into() };
        assert_eq!(notify(&p), "속보! T - w");
    }

    #[test]
    fn from_and_display() {
        assert_eq!(Fahrenheit::from(Celsius(0.0)), Fahrenheit(32.0));
        assert_eq!(Celsius(21.5).to_string(), "21.5°C");
        assert_eq!(Celsius::default(), Celsius(0.0));
    }
}
```

## 트레이트 객체와 연산자 오버로딩

`Vec<Box<dyn Trait>>`로 이종 컬렉션을 만들고, `std::ops::Add` 트레이트를 구현해 `+`를 쓰는 예입니다. `PartialOrd`를 파생해 비교도 합니다.

```rust
use std::ops::Add;

trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;
    fn speak(&self) -> String {
        format!("{}: {}", self.name(), self.sound())
    }
}

struct Dog;
struct Cat {
    lives: u8,
}

impl Animal for Dog {
    fn name(&self) -> String {
        "개".to_string()
    }
    fn sound(&self) -> String {
        "멍멍".to_string()
    }
}

impl Animal for Cat {
    fn name(&self) -> String {
        format!("고양이({})", self.lives)
    }
    fn sound(&self) -> String {
        "야옹".to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Vec2 {
    x: i32,
    y: i32,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2 { x: self.x + o.x, y: self.y + o.y }
    }
}

fn main() {
    let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat { lives: 9 })];
    for a in &zoo {
        println!("{}", a.speak());
    }
    let v = Vec2 { x: 1, y: 2 } + Vec2 { x: 3, y: 4 };
    println!("{:?} {}", v, v > Vec2 { x: 4, y: 0 });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dyn_dispatch() {
        let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat { lives: 7 })];
        let lines: Vec<String> = zoo.iter().map(|a| a.speak()).collect();
        assert_eq!(lines, vec!["개: 멍멍", "고양이(7): 야옹"]);
    }

    #[test]
    fn add_and_compare() {
        let v = Vec2 { x: 1, y: 2 } + Vec2 { x: 3, y: 4 };
        assert_eq!(v, Vec2 { x: 4, y: 6 });
        assert!(v > Vec2 { x: 4, y: 0 });
    }
}
```

## 연관 타입과 블랭킷 구현

트레이트 안에 `type Item;`처럼 **연관 타입**을 두면 구현자가 타입을 하나로 정해 줍니다(`Iterator::Item`이 대표적). 또 `impl<T: Display> MyTrait for T`처럼 조건을 만족하는 모든 타입에 한꺼번에 구현하는 **블랭킷 구현**도 가능합니다.

```rust
use std::fmt::Display;

trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display> Shout for T {
    fn shout(&self) -> String {
        self.to_string().to_uppercase() + "!"
    }
}

trait Container {
    type Item;
    fn first(&self) -> Option<&Self::Item>;
}

struct Words(Vec<String>);

impl Container for Words {
    type Item = String;
    fn first(&self) -> Option<&String> {
        self.0.first()
    }
}

fn main() {
    println!("{}", "hello".shout());
    println!("{}", 42.shout());
    let w = Words(vec!["가".into(), "나".into()]);
    println!("{:?}", w.first());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blanket_impl() {
        assert_eq!("hi".shout(), "HI!");
        assert_eq!(7.shout(), "7!");
    }

    #[test]
    fn associated_type() {
        assert_eq!(Words(vec![]).first(), None);
        assert_eq!(Words(vec!["a".into()]).first(), Some(&"a".to_string()));
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 traits.rs
.\traits.exe

rustc --edition=2024 --test traits.rs
.\traits.exe
```

## 참고 자료

- [The Rust Book - 트레이트](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Rust By Example - Traits](https://doc.rust-lang.org/rust-by-example/trait.html)
- [std::fmt::Display](https://doc.rust-lang.org/std/fmt/trait.Display.html)
- [std::convert::From](https://doc.rust-lang.org/std/convert/trait.From.html)
- [std::default::Default](https://doc.rust-lang.org/std/default/trait.Default.html)
