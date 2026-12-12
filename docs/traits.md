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

### impl Trait와 트레이트 바운드 비교

둘 다 "이 트레이트를 구현한 타입"을 받는다는 뜻이다. `fn f(x: impl Display)`는 `fn f<T: Display>(x: T)`의 **축약 문법**이다.

| 구분 | `impl Trait` (인자 위치) | 트레이트 바운드 `<T: Trait>` |
| --- | --- | --- |
| 문법 | `fn f(a: impl Summary)` | `fn f<T: Summary>(a: T)` |
| 인자가 여럿일 때 | 인자마다 **서로 다른 타입** 가능 | 같은 `T`를 쓰면 **같은 타입**이어야 한다 |
| 타입 이름 | 붙일 수 없다 | `T`로 이름을 붙여 반환 타입, 본문, 다른 바운드에서 재사용 |
| 명시적 타입 지정(`f::<T>`) | 불가 (`impl Trait` 인자에는) | 가능 |
| 복잡한 조건 | 읽기 어렵다 | `where` 절로 정리 |
| 적합한 경우 | 간단한 함수, 인자가 하나 | 같은 타입 강제, `T` 재사용, 복잡한 바운드 |

둘의 동작(정적 디스패치, 단형성화)은 같다. 성능 차이는 없고 표현력의 차이만 있다.

### 반환 위치의 impl Trait

반환 타입에 쓰면 **"어떤 구체 타입인지 숨기고 이 트레이트를 구현한다는 것만 약속"**한다.

- 클로저와 반복자 어댑터처럼 **이름을 쓸 수 없거나 너무 긴 타입**을 반환할 때 유용하다.
- 구체 타입은 컴파일 시점에 **하나로 정해져야** 한다. `if`/`else`가 서로 다른 타입을 반환하면 오류이다. 이 경우 `Box<dyn Trait>`를 쓴다.
- 구조체 필드 타입에는 쓸 수 없다(E0562).

| 상황 | 선택 |
| --- | --- |
| 인자 하나, 간단한 조건 | `impl Trait` |
| 같은 타입 강제, 타입 이름 재사용 | `<T: Trait>` |
| 조건이 길다 | `where` 절 |
| 반환 타입이 클로저·반복자 | `-> impl Trait` |
| 반환 타입이 분기마다 다름, 이종 컬렉션 | `Box<dyn Trait>` |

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

### 그 밖에 자주 구현하는 표준 트레이트

| 트레이트 | 역할 | 비고 |
| --- | --- | --- |
| `FromStr` | `"문자열".parse::<T>()` | `type Err`를 정하고 `from_str`을 구현 |
| `TryFrom<T>` / `TryInto<T>` | 실패할 수 있는 변환 | `type Error`를 정한다. `TryFrom`만 구현하면 `try_into()`도 제공 |
| `AsRef<T>` | 값싼 참조 변환 | `fn f(p: impl AsRef<str>)`로 `String`과 `&str`을 모두 받는다 |
| `Iterator` | `for` 순회와 어댑터 | `next()` 하나만 구현하면 `map`, `filter`, `sum` 등을 자동으로 쓴다 |
| `Drop` | 값이 사라질 때 정리 | 직접 호출할 수 없고 `drop(x)`로 앞당겨 해제 |
| `Hash` | `HashMap`/`HashSet` 키 | `#[derive(Hash)]`, `Eq`와 함께 일관되게 구현 |
| `Deref` | `*x`와 자동 역참조 | 스마트 포인터용 |

연산자도 트레이트이다: `+` `Add`, `-` `Sub`, `*` `Mul`, `/` `Div`, `[]` `Index`, `-x` `Neg`, `+=` `AddAssign`, `==` `PartialEq`, `<` `PartialOrd`. `Add<Rhs = Self>`처럼 **트레이트 자체가 제네릭**이면 같은 타입에 여러 번 구현할 수 있다(`Vec2 + Vec2`, `Vec2 + i32`).

`derive(PartialOrd)`는 필드를 **선언 순서대로** 비교한다. 다른 기준이 필요하면 `Ord::cmp`를 직접 구현하고 `PartialOrd::partial_cmp`는 `Some(self.cmp(other))`로 위임한다. `f64`는 `NaN` 때문에 `Ord`가 아니므로 정렬은 `sort_by(|a, b| a.partial_cmp(b).unwrap())` 또는 `total_cmp`를 쓴다.

## 슈퍼트레이트, 연관 상수, 연관 함수

- **슈퍼트레이트**: `trait Describe: Display`처럼 쓰면 `Describe`를 구현하는 타입은 `Display`도 구현해야 하고, `Describe`의 기본 메서드에서 `Display`를 바로 쓸 수 있다.
- **연관 상수**: `const SIDES: u32;`처럼 타입마다 다른 상수를 둔다. `S::SIDES`로 접근한다.
- **연관 함수**: `self`가 없는 `fn unit() -> Self`는 `S::unit()`으로 호출한다. 트레이트 객체로 쓰려면 `where Self: Sized`를 붙여 객체 안전성에서 제외해야 한다.
- **연관 타입 vs 제네릭 트레이트**: 타입이 구현마다 하나로 정해지면 연관 타입(`Iterator::Item`), 한 타입에 여러 구현이 필요하면 제네릭 트레이트(`From<T>`, `Add<Rhs>`).
- **확장 트레이트**: 외부 타입(`str`, `Vec<T>`)에 내 트레이트를 구현하면 메서드를 덧붙일 수 있다. 고아 규칙에 맞게 **트레이트가 내 것**이어야 하고, 사용하는 쪽에서 `use`가 필요하다.

## 트레이트 객체 dyn Trait

제네릭은 컴파일 시점에 타입이 하나로 정해집니다. 서로 다른 타입을 한 컬렉션에 담으려면 `Box<dyn Trait>`나 `&dyn Trait`처럼 **트레이트 객체**를 씁니다. 호출은 vtable을 거치는 동적 디스패치로 이루어집니다. 자세한 비교와 객체 안전성은 24장에서 다룹니다.

- 제네릭(`T: Trait`): 정적 디스패치, 빠르고 단형성화됨, 타입이 하나로 고정
- `dyn Trait`: 동적 디스패치, 이종 컬렉션 가능, 약간의 간접 호출 비용

## 흔한 실수

- 트레이트 메서드를 호출하려면 **트레이트가 스코프에 있어야** 합니다(`use`).
- 두 트레이트가 같은 이름의 메서드를 가지면 `Trait::method(&x)` 또는 `<Type as Trait>::method(&x)`로 구분합니다.
- 고아 규칙을 어기는 구현은 컴파일 오류가 납니다.
- `derive(PartialEq)`는 모든 필드가 `PartialEq`여야 합니다.
- `Ord`만 직접 구현하고 `PartialOrd`를 다른 기준으로 구현하면 `<`와 `sort`의 결과가 어긋난다. 항상 `partial_cmp`는 `Some(self.cmp(other))`로 맞춘다.
- `Eq`와 `Hash`는 일관되어야 한다. `a == b`이면 해시도 같아야 한다.
- 메서드가 `Self`를 값으로 반환하거나 제네릭 메서드를 가지면 트레이트 객체로 쓸 수 없다(객체 안전하지 않음).
- 구체 타입의 고유 메서드(`h.fly()`)가 트레이트 메서드보다 우선한다. 트레이트 쪽을 부르려면 `Pilot::fly(&h)`처럼 쓴다.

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

## 슈퍼트레이트와 표준 트레이트 구현 예제

슈퍼트레이트, 연관 상수·함수, `FromStr`/`TryFrom`/`Ord` 직접 구현, `Iterator` 구현, 확장 트레이트, 같은 이름 메서드 구분을 한 파일에서 확인한다.

```rust
use std::cmp::Ordering;
use std::convert::TryFrom;
use std::fmt::{self, Display};
use std::str::FromStr;

// 1. 슈퍼트레이트: Describe를 구현하려면 Display도 구현해야 한다
trait Describe: Display {
    fn describe(&self) -> String {
        format!("[{}]", self) // Display를 바로 쓸 수 있다
    }
}

// 2. 연관 상수와 연관 함수
trait Shape {
    const SIDES: u32;
    fn area(&self) -> f64;
    fn unit() -> Self
    where
        Self: Sized;
}

struct Square(f64);
struct Triangle(f64, f64);

impl Shape for Square {
    const SIDES: u32 = 4;
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn unit() -> Self {
        Square(1.0)
    }
}

impl Shape for Triangle {
    const SIDES: u32 = 3;
    fn area(&self) -> f64 {
        self.0 * self.1 / 2.0
    }
    fn unit() -> Self {
        Triangle(1.0, 1.0)
    }
}

fn info<S: Shape>() -> (u32, f64) {
    (S::SIDES, S::unit().area())
}

// 3. 표준 트레이트 직접 구현: Display, FromStr, TryFrom, Ord
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Version {
    major: u32,
    minor: u32,
}

impl Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "v{}.{}", self.major, self.minor)
    }
}

impl Describe for Version {}

impl FromStr for Version {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix('v').unwrap_or(s);
        let (a, b) = s.split_once('.').ok_or("'.'이 없습니다")?;
        Ok(Version {
            major: a.parse().map_err(|_| format!("major가 숫자가 아님: {a}"))?,
            minor: b.parse().map_err(|_| format!("minor가 숫자가 아님: {b}"))?,
        })
    }
}

impl TryFrom<(i64, i64)> for Version {
    type Error = &'static str;
    fn try_from((a, b): (i64, i64)) -> Result<Self, Self::Error> {
        if a < 0 || b < 0 {
            return Err("음수 버전");
        }
        Ok(Version { major: a as u32, minor: b as u32 })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major.cmp(&other.major).then(self.minor.cmp(&other.minor))
    }
}

// 4. Iterator 구현: next()만 만들면 어댑터를 모두 쓸 수 있다
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0 + 1)
        }
    }
}

// 5. 확장 트레이트: 기존 타입(str)에 메서드 추가
trait StrExt {
    fn word_count(&self) -> usize;
}

impl StrExt for str {
    fn word_count(&self) -> usize {
        self.split_whitespace().count()
    }
}

// 6. 같은 이름의 메서드 구분
trait Pilot {
    fn fly(&self) -> &'static str;
}
trait Wizard {
    fn fly(&self) -> &'static str;
}
struct Human;
impl Pilot for Human {
    fn fly(&self) -> &'static str {
        "기장: 이륙합니다"
    }
}
impl Wizard for Human {
    fn fly(&self) -> &'static str {
        "마법사: 날아라!"
    }
}
impl Human {
    fn fly(&self) -> &'static str {
        "사람: 팔을 흔든다"
    }
}

fn main() {
    println!("{:?} {:?}", info::<Square>(), info::<Triangle>());

    let v: Version = "v1.2".parse().unwrap();
    println!("{} {}", v, v.describe());
    println!("{:?}", "1.x".parse::<Version>());
    println!("{:?}", Version::try_from((2, -1)));
    let mut vs = vec![
        Version { major: 1, minor: 10 },
        Version { major: 1, minor: 2 },
        Version { major: 0, minor: 9 },
    ];
    vs.sort();
    println!("{}", vs.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" < "));
    println!("{:?}", vs.iter().max());

    println!("{:?}", Countdown(3).collect::<Vec<_>>());
    println!("{}", Countdown(4).filter(|n| n % 2 == 0).sum::<u32>());

    println!("{}", "a b  c".word_count());

    let h = Human;
    println!("{} / {} / {}", h.fly(), Pilot::fly(&h), <Human as Wizard>::fly(&h));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assoc_const_and_fn() {
        assert_eq!(info::<Square>(), (4, 1.0));
        assert_eq!(info::<Triangle>(), (3, 0.5));
    }

    #[test]
    fn supertrait_default_uses_display() {
        let v = Version { major: 1, minor: 2 };
        assert_eq!(v.describe(), "[v1.2]");
    }

    #[test]
    fn from_str_and_try_from() {
        assert_eq!("v3.4".parse::<Version>(), Ok(Version { major: 3, minor: 4 }));
        assert!("3".parse::<Version>().is_err());
        assert!("a.1".parse::<Version>().unwrap_err().contains("major"));
        assert_eq!(Version::try_from((2, -1)), Err("음수 버전"));
        let v: Result<Version, _> = (1i64, 0i64).try_into();
        assert_eq!(v, Ok(Version { major: 1, minor: 0 }));
    }

    #[test]
    fn ord_sorts_versions() {
        let a = Version { major: 1, minor: 10 };
        let b = Version { major: 1, minor: 2 };
        assert!(a > b);
        assert_eq!(a.max(b), a);
    }

    #[test]
    fn custom_iterator_gets_adapters() {
        assert_eq!(Countdown(3).collect::<Vec<_>>(), vec![3, 2, 1]);
        assert_eq!(Countdown(0).next(), None);
    }

    #[test]
    fn extension_trait() {
        assert_eq!("a b  c".word_count(), 3);
        assert_eq!(String::from("x y").word_count(), 2);
    }

    #[test]
    fn disambiguation() {
        let h = Human;
        assert_eq!(h.fly(), "사람: 팔을 흔든다");
        assert_eq!(Pilot::fly(&h), "기장: 이륙합니다");
        assert_eq!(<Human as Wizard>::fly(&h), "마법사: 날아라!");
    }
}
```

```text
(4, 1.0) (3, 0.5)
v1.2 [v1.2]
Err("minor가 숫자가 아님: x")
Err("음수 버전")
v0.9 < v1.2 < v1.10
Some(Version { major: 1, minor: 10 })
[3, 2, 1]
6
3
사람: 팔을 흔든다 / 기장: 이륙합니다 / 마법사: 날아라!
```

## impl Trait와 트레이트 바운드 예제

인자·반환 위치의 `impl Trait`, 트레이트 바운드, `where` 절, `Box<dyn Trait>`를 한 파일에서 비교한다.

```rust
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;

trait Summary {
    fn summarize(&self) -> String;
}

struct Post(String);
struct Tweet(String);

impl Summary for Post {
    fn summarize(&self) -> String {
        format!("글: {}", self.0)
    }
}
impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("트윗: {}", self.0)
    }
}

// 1. 인자 위치 impl Trait: 인자마다 서로 다른 타입이 가능
fn print_both(a: &impl Summary, b: &impl Summary) -> String {
    format!("{} | {}", a.summarize(), b.summarize())
}

// 2. 트레이트 바운드: 두 인자가 같은 타입 T여야 한다
fn print_same<T: Summary>(a: &T, b: &T) -> String {
    format!("{} | {}", a.summarize(), b.summarize())
}

// 3. 바운드는 T를 여러 곳에서 재사용할 수 있다 (반환 타입 포함)
fn pick_larger<T: PartialOrd + Copy>(a: T, b: T) -> T {
    if a >= b { a } else { b }
}

// 4. 복잡한 바운드는 where 절이 읽기 쉽다
fn show_all<K, V>(map: &HashMap<K, V>) -> Vec<String>
where
    K: Display + Ord + Hash,
    V: Debug,
{
    let mut keys: Vec<&K> = map.keys().collect();
    keys.sort();
    keys.into_iter().map(|k| format!("{k}={:?}", map[k])).collect()
}

// 5. 반환 위치 impl Trait: 구체 타입을 숨긴다 (클로저, 반복자에 유용)
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn evens_squared(limit: u32) -> impl Iterator<Item = u32> {
    (1..=limit).filter(|n| n % 2 == 0).map(|n| n * n)
}

// 6. 반환 타입은 하나의 구체 타입이어야 한다 -> 분기에 따라 다르면 Box<dyn Trait>
fn make_summary(is_post: bool, text: &str) -> Box<dyn Summary> {
    if is_post {
        Box::new(Post(text.to_string()))
    } else {
        Box::new(Tweet(text.to_string()))
    }
}

// 7. 두 문법을 섞을 수 있다
fn describe<T: Debug>(value: T, label: impl Display) -> String {
    format!("{label}: {value:?}")
}

fn main() {
    let p = Post("제네릭".into());
    let t = Tweet("안녕".into());
    println!("{}", print_both(&p, &t)); // 서로 다른 타입 가능
    println!("{}", print_same(&p, &Post("또".into())));
    // print_same(&p, &t); // 오류 E0308: T가 Post와 Tweet 둘 다일 수 없다
    println!("{} {}", pick_larger(3, 9), pick_larger(2.5, 1.5));

    let m = HashMap::from([("b", 2), ("a", 1)]);
    println!("{:?}", show_all(&m));

    let add5 = make_adder(5);
    println!("{}", add5(10));
    println!("{:?}", evens_squared(6).collect::<Vec<_>>());

    println!("{}", make_summary(true, "A").summarize());
    println!("{}", make_summary(false, "B").summarize());
    println!("{}", describe(vec![1, 2], "목록"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impl_arg_allows_different_types() {
        let s = print_both(&Post("a".into()), &Tweet("b".into()));
        assert_eq!(s, "글: a | 트윗: b");
    }

    #[test]
    fn bound_forces_same_type() {
        let s = print_same(&Tweet("a".into()), &Tweet("b".into()));
        assert_eq!(s, "트윗: a | 트윗: b");
    }

    #[test]
    fn bound_reuses_t_in_return() {
        assert_eq!(pick_larger(3, 9), 9);
        assert_eq!(pick_larger('a', 'Z'), 'a');
    }

    #[test]
    fn where_clause() {
        let m = HashMap::from([("b", 2), ("a", 1)]);
        assert_eq!(show_all(&m), vec!["a=1", "b=2"]);
    }

    #[test]
    fn impl_return_hides_type() {
        assert_eq!(make_adder(2)(3), 5);
        assert_eq!(evens_squared(6).collect::<Vec<_>>(), vec![4, 16, 36]);
    }

    #[test]
    fn dyn_for_different_branches() {
        assert_eq!(make_summary(true, "x").summarize(), "글: x");
        assert_eq!(make_summary(false, "x").summarize(), "트윗: x");
    }

    #[test]
    fn mixed_syntax() {
        assert_eq!(describe("a", 1), "1: \"a\"");
    }
}
```

```text
글: 제네릭 | 트윗: 안녕
글: 제네릭 | 글: 또
9 2.5
["a=1", "b=2"]
15
[4, 16, 36]
글: A
트윗: B
목록: [1, 2]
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
