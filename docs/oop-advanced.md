# 객체지향 심화

[24장 객체지향 프로그래밍](/docs/oop)에서 다룬 내용을 더 깊게 보강하는 장입니다. 필요한 항목만 골라 읽어도 됩니다.

1. Rust와 전통 OOP 개념 대응표
2. 캡슐화 심화: 가시성 단계, 검증 생성자, 빌더
3. 상속 대체 심화: 슈퍼트레이트, 블랭킷 구현, 확장 트레이트, 위임
4. 다형성 심화: `Any` 다운캐스팅, 스마트 포인터별 트레이트 객체, `impl Trait`, 트레이트 객체 복제
5. 객체 같은 동작을 주는 트레이트: 연산자, `Default`, `From`, `Drop`
6. 디자인 패턴: 전략과 커맨드
7. 트레이트 객체의 흔한 컴파일 에러

## Rust와 전통 OOP 개념 대응표

| 전통 OOP(Java/C++) | Rust | 비고 |
| --- | --- | --- |
| 클래스 | `struct`/`enum` + `impl` | 데이터와 메서드가 분리되어 선언됨 |
| 생성자 | `new` 같은 연관 함수, `Default`, `From` | 특별한 문법 없음, 실패하면 `Result` 반환 |
| 소멸자 | `Drop` 트레이트 | 스코프를 벗어나면 자동 호출, 직접 호출 불가 |
| 인터페이스 | `trait` | 기본 구현과 연관 타입도 가능 |
| 추상 클래스 | 기본 구현이 있는 `trait` | 필드는 가질 수 없음 |
| 상속(extends) | 컴포지션 + 트레이트, 슈퍼트레이트 | 데이터 상속은 없음 |
| 가상 함수(virtual) | `dyn Trait` 메서드 호출 | vtable을 통한 동적 디스패치 |
| 템플릿/제네릭 | `<T: Trait>` | 단형화되어 정적 디스패치 |
| `public`/`private` | `pub` / 기본 비공개 | 단위가 클래스가 아니라 **모듈** |
| `protected` | `pub(super)`, `pub(crate)` | 상속이 없으므로 범위를 모듈 트리로 제한 |
| `instanceof`/캐스팅 | `Any::downcast_ref`, `match` | 꼭 필요할 때만 사용 |
| `null` | `Option<T>` | 널 참조 없음 |
| 예외 | `Result<T, E>`, `panic!` | 복구 가능한 에러는 값으로 반환 |
| 오버로딩 | 없음 (트레이트 + 제네릭, 연산자 트레이트) | 같은 이름의 메서드를 인자만 달리해 중복 정의할 수 없음 |

핵심 차이는 "접근 제어의 단위가 모듈"이고 "다형성이 상속이 아니라 트레이트로 표현된다"는 점입니다.

## 캡슐화 심화

가시성은 네 단계로 나뉩니다.

| 선언 | 보이는 범위 |
| --- | --- |
| (없음) | 선언된 모듈과 그 하위 모듈 |
| `pub(super)` | 부모 모듈까지 |
| `pub(crate)` | 같은 크레이트 전체 |
| `pub` | 크레이트 밖까지 |

불변식을 지키려면 **생성 시점에 검증**하고 올바른 값만 존재하게 만드는 것이 가장 강력합니다. 아래의 `Email`은 비공개 필드와 `parse`로 "항상 유효한 이메일"만 만들 수 있게 하고, `ServerBuilder`는 선택 옵션이 많은 객체를 단계적으로 만들면서 `build`에서 조합 검증을 합니다.

```rust
mod account {
    #[derive(Debug, PartialEq)]
    pub enum EmailError {
        Empty,
        MissingAt,
    }

    // 필드가 비공개이므로 parse를 거치지 않고는 만들 수 없다.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Email(String);

    impl Email {
        pub fn parse(input: &str) -> Result<Self, EmailError> {
            let s = input.trim();
            if s.is_empty() {
                return Err(EmailError::Empty);
            }
            if !s.contains('@') {
                return Err(EmailError::MissingAt);
            }
            Ok(Email(s.to_lowercase()))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }

    pub mod audit {
        // account 모듈 안에서만 호출할 수 있다.
        pub(super) fn secret() -> u32 {
            42
        }
    }

    pub fn reveal() -> u32 {
        audit::secret()
    }

    // 같은 크레이트 안에서만 보인다.
    pub(crate) fn internal_id() -> u32 {
        7
    }
}

use account::Email;

#[derive(Debug, PartialEq)]
struct Server {
    host: String,
    port: u16,
    tls: bool,
}

struct ServerBuilder {
    host: String,
    port: u16,
    tls: bool,
}

impl ServerBuilder {
    fn new(host: &str) -> Self {
        ServerBuilder {
            host: host.to_string(),
            port: 80,
            tls: false,
        }
    }

    // self를 받아 self를 돌려주므로 메서드 체이닝이 가능하다.
    fn port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    fn tls(mut self, on: bool) -> Self {
        self.tls = on;
        self
    }

    fn build(self) -> Result<Server, String> {
        if self.tls && self.port == 80 {
            return Err("TLS는 80 포트를 쓸 수 없습니다".to_string());
        }
        Ok(Server {
            host: self.host,
            port: self.port,
            tls: self.tls,
        })
    }
}

fn main() {
    println!("{:?}", Email::parse("  Hello@Example.COM "));
    println!("{:?}", Email::parse("nope"));
    println!("reveal={}, id={}", account::reveal(), account::internal_id());

    let server = ServerBuilder::new("localhost").port(8443).tls(true).build();
    println!("{:?}", server);
    let bad = ServerBuilder::new("localhost").tls(true).build();
    println!("{:?}", bad);
}

#[cfg(test)]
mod tests {
    use super::account::EmailError;
    use super::*;

    #[test]
    fn email_is_normalized_and_validated() {
        assert_eq!(Email::parse(" A@B.com ").unwrap().as_str(), "a@b.com");
        assert_eq!(Email::parse("  "), Err(EmailError::Empty));
        assert_eq!(Email::parse("abc"), Err(EmailError::MissingAt));
    }

    #[test]
    fn visibility_levels_work() {
        assert_eq!(account::reveal(), 42);
        assert_eq!(account::internal_id(), 7);
    }

    #[test]
    fn builder_validates_combination() {
        let ok = ServerBuilder::new("h").port(443).tls(true).build().unwrap();
        assert_eq!(ok, Server { host: "h".into(), port: 443, tls: true });
        assert!(ServerBuilder::new("h").tls(true).build().is_err());
    }
}
```

```text
Ok(Email("hello@example.com"))
Err(MissingAt)
reveal=42, id=7
Ok(Server { host: "localhost", port: 8443, tls: true })
Err("TLS는 80 포트를 쓸 수 없습니다")
```

예제 따라가기:

- `Email(String)`의 필드가 비공개라서 `Email("x".into())`처럼 직접 만들 수 없고, 반드시 검증된 `parse`를 거칩니다. 그래서 `Email`을 받는 함수는 다시 검증할 필요가 없습니다.
- `pub(super) fn secret`은 `audit` 밖에서는 직접 호출할 수 없고, 부모인 `account`의 `reveal`을 통해서만 노출됩니다.
- 빌더는 `self`를 값으로 받아 소유권을 계속 넘기므로 `build` 이후에는 빌더를 다시 쓸 수 없습니다. 중간 상태가 외부에 노출되지 않는다는 장점이 있습니다.

## 상속 대체 심화

슈퍼트레이트는 "이 트레이트를 구현하려면 먼저 저 트레이트를 구현해야 한다"는 관계로, 상속과 비슷하게 기능을 쌓되 **데이터는 상속하지 않습니다**. 블랭킷 구현은 조건을 만족하는 모든 타입에 한꺼번에 기능을 붙이고, 확장 트레이트는 이미 있는 타입(`str` 등)에 메서드를 추가합니다. 위임은 같은 트레이트를 구현하는 래퍼로 동작을 덧씌웁니다.

```rust
use std::fmt::Display;

// 1. 슈퍼트레이트: Greeter를 구현하려면 Named도 구현해야 한다.
trait Named {
    fn name(&self) -> String;
}

trait Greeter: Named {
    fn greet(&self) -> String {
        format!("안녕하세요, {}!", self.name())
    }
}

struct User(String);

impl Named for User {
    fn name(&self) -> String {
        self.0.clone()
    }
}

impl Greeter for User {}

// 2. 블랭킷 구현: Display를 구현한 모든 타입이 shout를 갖는다.
trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display> Shout for T {
    fn shout(&self) -> String {
        format!("{}!", self).to_uppercase()
    }
}

// 3. 확장 트레이트: 표준 라이브러리 타입 str에 메서드를 추가한다.
trait StrExt {
    fn word_count(&self) -> usize;
}

impl StrExt for str {
    fn word_count(&self) -> usize {
        self.split_whitespace().count()
    }
}

// 4. 위임(데코레이터): 같은 트레이트를 구현하는 래퍼로 동작을 덧씌운다.
trait Logger {
    fn log(&self, message: &str) -> String;
}

struct Plain;

impl Logger for Plain {
    fn log(&self, message: &str) -> String {
        message.to_string()
    }
}

struct Prefixed<L: Logger> {
    inner: L,
    prefix: &'static str,
}

impl<L: Logger> Logger for Prefixed<L> {
    fn log(&self, message: &str) -> String {
        format!("[{}] {}", self.prefix, self.inner.log(message))
    }
}

fn main() {
    let user = User("철수".to_string());
    println!("{}", user.greet());

    // 트레이트 객체 업캐스팅: &dyn Greeter -> &dyn Named
    let greeter: &dyn Greeter = &user;
    let named: &dyn Named = greeter;
    println!("{}", named.name());

    println!("{} / {}", "hello".shout(), 42.shout());
    println!("{}", "the quick brown fox".word_count());

    let logger = Prefixed { inner: Prefixed { inner: Plain, prefix: "app" }, prefix: "INFO" };
    println!("{}", logger.log("시작"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supertrait_and_upcasting() {
        let user = User("영희".to_string());
        assert_eq!(user.greet(), "안녕하세요, 영희!");
        let greeter: &dyn Greeter = &user;
        let named: &dyn Named = greeter;
        assert_eq!(named.name(), "영희");
    }

    #[test]
    fn blanket_and_extension_traits() {
        assert_eq!("rust".shout(), "RUST!");
        assert_eq!(3.5.shout(), "3.5!");
        assert_eq!("a b  c".word_count(), 3);
    }

    #[test]
    fn delegation_stacks_wrappers() {
        let logger = Prefixed { inner: Prefixed { inner: Plain, prefix: "a" }, prefix: "b" };
        assert_eq!(logger.log("x"), "[b] [a] x");
    }
}
```

```text
안녕하세요, 철수!
철수
HELLO! / 42!
4
[INFO] [app] 시작
```

예제 따라가기:

- `Greeter`의 기본 구현은 `self.name()`을 쓸 수 있는데, 슈퍼트레이트가 `Named` 구현을 보장하기 때문입니다.
- `&dyn Greeter`를 `&dyn Named`로 바꾸는 **트레이트 객체 업캐스팅**은 Rust 1.86부터 안정화되었습니다.
- 블랭킷 구현 덕분에 `"hello"`와 `42`처럼 서로 다른 타입 모두 `shout()`를 호출할 수 있습니다. 표준 라이브러리의 `ToString`도 같은 방식입니다.
- 확장 트레이트는 **고아 규칙** 때문에 내 트레이트를 외부 타입에 구현하는 경우만 허용됩니다(외부 트레이트를 외부 타입에 구현할 수는 없습니다).
- `Prefixed`는 `Logger`를 구현하면서 `Logger`를 필드로 가지므로 여러 겹으로 쌓을 수 있습니다.

## 다형성 심화

트레이트 객체에서 원래 타입으로 돌아가야 할 때는 `Any`를 씁니다. 이를 위해 트레이트에 `as_any` 메서드를 두는 것이 관용적인 방법입니다. 또한 트레이트 객체는 `&dyn`, `Box<dyn>`, `Rc<dyn>`처럼 포인터 종류에 따라 소유권이 달라지고, `Clone`은 객체 안전하지 않으므로 `clone_box` 패턴으로 복제를 지원합니다.

```rust
use std::any::Any;
use std::rc::Rc;

trait Component {
    fn name(&self) -> String;
    fn as_any(&self) -> &dyn Any;
}

struct Button {
    label: String,
}

struct Slider {
    value: i32,
}

impl Component for Button {
    fn name(&self) -> String {
        format!("Button({})", self.label)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Component for Slider {
    fn name(&self) -> String {
        format!("Slider({})", self.value)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

// 포인터 종류별 트레이트 객체
fn describe(c: &dyn Component) -> String {
    c.name() // 빌려서 사용
}

fn consume(c: Box<dyn Component>) -> String {
    format!("소비: {}", c.name()) // 소유권을 가져감
}

fn share(c: Rc<dyn Component>) -> (String, usize) {
    (c.name(), Rc::strong_count(&c)) // 여러 곳에서 공유
}

// impl Trait: 구체 타입을 숨기지만 정적 디스패치 (타입은 하나)
fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

// 트레이트 객체 복제: clone_box 패턴
trait Shape: ShapeClone {
    fn area(&self) -> f64;
}

trait ShapeClone {
    fn clone_box(&self) -> Box<dyn Shape>;
}

impl<T: 'static + Shape + Clone> ShapeClone for T {
    fn clone_box(&self) -> Box<dyn Shape> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn Shape> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

#[derive(Clone)]
struct Square(f64);

#[derive(Clone)]
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0
    }
}

fn main() {
    let items: Vec<Box<dyn Component>> = vec![
        Box::new(Button { label: "확인".to_string() }),
        Box::new(Slider { value: 7 }),
    ];

    for item in &items {
        match item.as_any().downcast_ref::<Button>() {
            Some(b) => println!("버튼 라벨: {}", b.label),
            None => println!("버튼이 아님: {}", describe(item.as_ref())),
        }
    }

    let shared: Rc<dyn Component> = Rc::new(Slider { value: 1 });
    let _other = Rc::clone(&shared);
    println!("{:?}", share(shared));
    println!("{}", consume(Box::new(Button { label: "취소".to_string() })));
    println!("{:?}", evens(10).collect::<Vec<_>>());

    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2.0)), Box::new(Circle(1.0))];
    let copy = shapes.clone();
    println!("{:?}", copy.iter().map(|s| s.area()).collect::<Vec<_>>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downcast_finds_concrete_type() {
        let c: Box<dyn Component> = Box::new(Slider { value: 3 });
        assert!(c.as_any().downcast_ref::<Button>().is_none());
        assert_eq!(c.as_any().downcast_ref::<Slider>().unwrap().value, 3);
    }

    #[test]
    fn pointer_kinds() {
        let rc: Rc<dyn Component> = Rc::new(Button { label: "a".into() });
        let _second = Rc::clone(&rc);
        assert_eq!(share(rc), ("Button(a)".to_string(), 2));
        assert_eq!(consume(Box::new(Slider { value: 1 })), "소비: Slider(1)");
    }

    #[test]
    fn impl_trait_and_clone_box() {
        assert_eq!(evens(7).collect::<Vec<_>>(), [0, 2, 4, 6]);
        let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(3.0))];
        let copy = shapes.clone();
        assert_eq!(copy[0].area(), 9.0);
        assert_eq!(shapes.len(), 1);
    }
}
```

```text
버튼 라벨: 확인
버튼이 아님: Slider(7)
("Slider(1)", 2)
소비: Button(취소)
[0, 2, 4, 6, 8]
[4.0, 3.0]
```

예제 따라가기:

- `as_any`가 `&dyn Any`를 돌려주므로 `downcast_ref::<Button>()`으로 실제 타입을 확인할 수 있습니다. 타입이 다르면 `None`입니다. 다운캐스팅이 자주 필요하다면 설계를 `enum`으로 바꾸는 것도 고려하세요.
- `&dyn`은 빌리기, `Box<dyn>`은 단독 소유, `Rc<dyn>`은 공유 소유입니다. 스레드 사이에서 공유한다면 `Arc<dyn Trait + Send + Sync>`를 씁니다.
- `impl Trait`은 반환 타입이 **하나의 구체 타입**일 때 쓰는 정적 디스패치이고, 서로 다른 타입을 한 컬렉션에 담으려면 `Box<dyn Trait>`가 필요합니다.
- `Clone`을 슈퍼트레이트로 두면 객체 안전성이 깨지므로, `clone_box`로 `Box<dyn Shape>`를 복제하고 `Clone for Box<dyn Shape>`를 직접 구현합니다.

## 객체 같은 동작을 주는 트레이트

연산자 오버로딩(`Add`, `Mul`), 기본값(`Default`), 변환(`From`), 소멸(`Drop`)은 클래스의 연산자, 생성자, 소멸자 역할을 합니다.

```rust
use std::cell::RefCell;
use std::fmt;
use std::ops::{Add, Mul};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, other: Vec2) -> Vec2 {
        Vec2 { x: self.x + other.x, y: self.y + other.y }
    }
}

// 스칼라 곱: Vec2 * f64
impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f64) -> Vec2 {
        Vec2 { x: self.x * k, y: self.y * k }
    }
}

impl From<(f64, f64)> for Vec2 {
    fn from((x, y): (f64, f64)) -> Self {
        Vec2 { x, y }
    }
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({:.1}, {:.1})", self.x, self.y)
    }
}

#[derive(Debug, Default, PartialEq)]
struct Config {
    name: String,
    retries: u32,
    verbose: bool,
}

// Drop: 스코프를 벗어날 때 자동으로 호출되는 소멸자
struct Guard {
    name: &'static str,
    log: Rc<RefCell<Vec<String>>>,
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("drop {}", self.name));
    }
}

fn main() {
    let a = Vec2::from((1.0, 2.0));
    let b: Vec2 = (3.0, 4.0).into();
    println!("{}", a + b * 2.0);
    println!("{:?}", Vec2::default());

    // 일부 필드만 지정하고 나머지는 기본값
    let config = Config { name: "app".to_string(), retries: 3, ..Default::default() };
    println!("{:?}", config);

    let log = Rc::new(RefCell::new(Vec::new()));
    {
        let _first = Guard { name: "first", log: Rc::clone(&log) };
        let _second = Guard { name: "second", log: Rc::clone(&log) };
        log.borrow_mut().push("스코프 안".to_string());
    }
    println!("{:?}", log.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operators_and_conversions() {
        let v = Vec2::from((1.0, 2.0)) + Vec2 { x: 1.0, y: 1.0 } * 3.0;
        assert_eq!(v, Vec2 { x: 4.0, y: 5.0 });
        assert_eq!(v.to_string(), "(4.0, 5.0)");
    }

    #[test]
    fn default_with_struct_update() {
        let c = Config { retries: 5, ..Default::default() };
        assert_eq!(c, Config { name: String::new(), retries: 5, verbose: false });
    }

    #[test]
    fn drop_runs_in_reverse_order() {
        let log = Rc::new(RefCell::new(Vec::new()));
        {
            let _a = Guard { name: "a", log: Rc::clone(&log) };
            let _b = Guard { name: "b", log: Rc::clone(&log) };
        }
        assert_eq!(*log.borrow(), ["drop b", "drop a"]);
    }
}
```

```text
(7.0, 10.0)
Vec2 { x: 0.0, y: 0.0 }
Config { name: "app", retries: 3, verbose: false }
["스코프 안", "drop second", "drop first"]
```

예제 따라가기:

- `a + b * 2.0`은 `(1,2) + (6,8)`이므로 `(7, 10)`입니다. `Mul<f64>`처럼 오른쪽 피연산자 타입을 바꿔 구현할 수 있습니다.
- `From`을 구현하면 `into()`도 공짜로 생깁니다.
- `..Default::default()`는 구조체 갱신 문법으로, 명시하지 않은 필드를 기본값으로 채웁니다.
- 변수는 **선언의 역순**으로 `drop`됩니다. `drop`을 직접 호출할 수는 없고, 먼저 해제하려면 `std::mem::drop(값)`을 씁니다.

## 디자인 패턴: 전략과 커맨드

전략(Strategy)은 알고리즘을 트레이트 객체로 갈아 끼우는 패턴이고, 커맨드(Command)는 동작을 객체로 만들어 기록하고 되돌리는(undo) 패턴입니다. 옵서버 패턴은 23장의 `Rc<RefCell<T>>`와 `Weak<T>` 예제를 참고하세요.

```rust
// 전략: 할인 정책을 런타임에 교체
trait Discount {
    fn apply(&self, price: u32) -> u32;
}

struct NoDiscount;
struct Percent(u32);
struct Fixed(u32);

impl Discount for NoDiscount {
    fn apply(&self, price: u32) -> u32 {
        price
    }
}

impl Discount for Percent {
    fn apply(&self, price: u32) -> u32 {
        price - price * self.0 / 100
    }
}

impl Discount for Fixed {
    fn apply(&self, price: u32) -> u32 {
        price.saturating_sub(self.0)
    }
}

struct Cart {
    items: Vec<u32>,
    discount: Box<dyn Discount>,
}

impl Cart {
    fn new(items: Vec<u32>) -> Self {
        Cart { items, discount: Box::new(NoDiscount) }
    }

    fn set_discount(&mut self, discount: Box<dyn Discount>) {
        self.discount = discount;
    }

    fn total(&self) -> u32 {
        self.discount.apply(self.items.iter().sum())
    }
}

// 커맨드: 실행과 취소를 가진 객체
trait Command {
    fn execute(&self, doc: &mut String);
    fn undo(&self, doc: &mut String);
}

struct Append(String);
struct Prefix(String);

impl Command for Append {
    fn execute(&self, doc: &mut String) {
        doc.push_str(&self.0);
    }
    fn undo(&self, doc: &mut String) {
        let new_len = doc.len() - self.0.len();
        doc.truncate(new_len);
    }
}

impl Command for Prefix {
    fn execute(&self, doc: &mut String) {
        doc.insert_str(0, &self.0);
    }
    fn undo(&self, doc: &mut String) {
        doc.drain(..self.0.len());
    }
}

#[derive(Default)]
struct Editor {
    doc: String,
    history: Vec<Box<dyn Command>>,
}

impl Editor {
    fn run(&mut self, command: Box<dyn Command>) {
        command.execute(&mut self.doc);
        self.history.push(command);
    }

    fn undo(&mut self) -> bool {
        match self.history.pop() {
            Some(command) => {
                command.undo(&mut self.doc);
                true
            }
            None => false,
        }
    }
}

fn main() {
    let mut cart = Cart::new(vec![10_000, 5_000]);
    println!("{}", cart.total());
    cart.set_discount(Box::new(Percent(10)));
    println!("{}", cart.total());
    cart.set_discount(Box::new(Fixed(20_000)));
    println!("{}", cart.total());

    let mut editor = Editor::default();
    editor.run(Box::new(Append("world".to_string())));
    editor.run(Box::new(Prefix("hello ".to_string())));
    println!("{}", editor.doc);
    editor.undo();
    println!("{}", editor.doc);
    editor.undo();
    let more = editor.undo();
    println!("{:?} {}", editor.doc, more);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strategy_can_be_swapped() {
        let mut cart = Cart::new(vec![100, 200]);
        assert_eq!(cart.total(), 300);
        cart.set_discount(Box::new(Percent(50)));
        assert_eq!(cart.total(), 150);
        cart.set_discount(Box::new(Fixed(1_000)));
        assert_eq!(cart.total(), 0);
    }

    #[test]
    fn commands_undo_in_reverse_order() {
        let mut editor = Editor::default();
        editor.run(Box::new(Append("b".into())));
        editor.run(Box::new(Prefix("a".into())));
        editor.run(Box::new(Append("c".into())));
        assert_eq!(editor.doc, "abc");
        assert!(editor.undo());
        assert_eq!(editor.doc, "ab");
        assert!(editor.undo());
        assert!(editor.undo());
        assert_eq!(editor.doc, "");
        assert!(!editor.undo());
    }
}
```

```text
15000
13500
0
hello world
world
"" false
```

예제 따라가기:

- `Cart`는 `Box<dyn Discount>` 필드 하나로 정책을 교체하며, `set_discount`로 실행 중에도 바꿀 수 있습니다. 정책이 컴파일 타임에 정해진다면 제네릭 `Cart<D: Discount>`가 더 빠릅니다.
- `Editor`는 실행한 명령을 `history`에 쌓고 `pop`으로 꺼내 `undo`합니다. 명령이 자기 되돌리기 방법을 알고 있으므로 `Editor`는 명령의 종류를 몰라도 됩니다.
- 마지막 `undo()`는 기록이 비었으므로 `false`를 돌려줍니다.

## 트레이트 객체의 흔한 컴파일 에러

**에러 1: `Vec<dyn Trait>`** (크기를 알 수 없음)

```rust,ignore
trait Shape { fn area(&self) -> f64; }
struct Sq(f64);
impl Shape for Sq { fn area(&self) -> f64 { self.0 * self.0 } }

fn main() {
    let v: Vec<dyn Shape> = vec![];
}
```

```text
error[E0277]: the size for values of type `dyn Shape` cannot be known at compilation time
note: required by an implicit `Sized` bound in `Vec`
```

`dyn Trait`은 크기가 정해지지 않은 타입이라 값으로 담을 수 없습니다. `Vec<Box<dyn Shape>>`처럼 포인터 뒤에 두세요.

**에러 2: `Clone` 슈퍼트레이트** (dyn 호환 아님)

```rust,ignore
trait Shape: Clone { fn area(&self) -> f64; }

fn main() {
    let v: Vec<Box<dyn Shape>> = vec![];
}
```

```text
error[E0038]: the trait `Shape` is not dyn compatible
note: ...because it requires `Self: Sized`
```

`Clone`은 `Sized`를 요구하므로 트레이트 객체로 쓸 수 없습니다. 위의 `clone_box` 패턴으로 해결합니다.

**에러 3: 트레이트 객체의 기본 수명은 `'static`**

```rust,ignore
trait Speak { fn say(&self) -> String; }
struct Dog<'a> { name: &'a str }
impl Speak for Dog<'_> { fn say(&self) -> String { format!("{} 멍멍", self.name) } }

fn make(name: &str) -> Box<dyn Speak> {
    Box::new(Dog { name })
}
```

```text
error: lifetime may not live long enough
  returning this value requires that `'1` must outlive `'static`
help: to declare that the trait object captures data from argument `name`, you can add an explicit `'_` lifetime bound
```

`Box<dyn Speak>`는 `Box<dyn Speak + 'static>`을 뜻하므로, 빌린 데이터를 담으려면 수명을 명시합니다.

```rust
trait Speak {
    fn say(&self) -> String;
}

struct Dog<'a> {
    name: &'a str,
}

impl Speak for Dog<'_> {
    fn say(&self) -> String {
        format!("{} 멍멍", self.name)
    }
}

// 반환 트레이트 객체가 name을 빌린다는 사실을 '_ 로 표현한다.
fn make(name: &str) -> Box<dyn Speak + '_> {
    Box::new(Dog { name })
}

fn main() {
    let owner = String::from("바둑이");
    println!("{}", make(&owner).say());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trait_object_borrows_argument() {
        let name = String::from("멍이");
        assert_eq!(make(&name).say(), "멍이 멍멍");
    }
}
```

```text
바둑이 멍멍
```

## PowerShell에서 테스트

각 예제를 `oop_advanced.rs` 같은 파일로 저장한 뒤 실행합니다.

```powershell
rustc --edition=2024 oop_advanced.rs
.\oop_advanced.exe

rustc --edition=2024 --test oop_advanced.rs
.\oop_advanced.exe
```n
## 참고 자료

- [The Rust Book - 객체지향 프로그래밍 특성](https://doc.rust-lang.org/book/ch18-00-oop.html)
- [The Rust Book - 고급 트레이트](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)
- [Rust By Example - Drop](https://doc.rust-lang.org/rust-by-example/trait/drop.html)
- [Rust By Example - 연산자 오버로딩](https://doc.rust-lang.org/rust-by-example/trait/ops.html)
- [std::any::Any](https://doc.rust-lang.org/std/any/trait.Any.html)
