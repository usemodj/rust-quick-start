# 트레이트 객체와 제네릭 트레이트 바운드

Rust에서 "트레이트를 만족하는 어떤 타입"을 다루는 방법은 크게 두 가지입니다.

- **제네릭 트레이트 바운드**: `fn run<T: Shape>(s: &T)` 또는 `fn run(s: &impl Shape)`
- **트레이트 객체**: `fn run(s: &dyn Shape)` 또는 `Box<dyn Shape>`

둘 다 같은 트레이트를 쓰지만 컴파일러가 코드를 만드는 방식과 할 수 있는 일이 다릅니다. 이 장은 두 방식을 나란히 비교하고, 언제 무엇을 골라야 하는지 예제로 정리합니다. 트레이트 기본은 [20장 트레이트](/docs/traits), 제네릭은 [19장 제네릭](/docs/generics)을 먼저 읽으세요.

- 한눈에 보는 차이
- 같은 일을 두 방식으로 작성하기
- 정적 디스패치와 동적 디스패치
- 서로 다른 타입을 한 컬렉션에 담기
- 객체 안전성(object safety)
- 반환 타입: `impl Trait`와 `Box<dyn Trait>`
- 비용 비교: 메모리와 호출
- 실전 예제: 플러그인 목록과 정적 파이프라인
- 선택 기준과 흔한 컴파일 에러

## 한눈에 보는 차이

| 항목 | 제네릭 바운드 (`T: Trait`, `impl Trait`) | 트레이트 객체 (`dyn Trait`) |
| --- | --- | --- |
| 타입 결정 시점 | 컴파일 시 | 실행 시 |
| 디스패치 | 정적(단형화된 직접 호출) | 동적(vtable 간접 호출) |
| 코드 크기 | 사용한 타입마다 복사되어 커질 수 있음 | 함수 하나로 공유 |
| 호출 성능 | 인라인 가능, 가장 빠름 | 간접 호출, 인라인 어려움 |
| 서로 다른 타입을 한 `Vec`에 | 불가(한 번에 한 타입) | 가능 |
| 값의 크기 | 컴파일 시 알려짐(`Sized`) | 모름, 포인터 뒤에 둠(`&`, `Box`) |
| 쓸 수 있는 트레이트 | 거의 모두 | 객체 안전한 트레이트만 |
| 제네릭 메서드, `Self` 반환 | 가능 | 제한됨 |
| 외부 코드가 구현 추가 | 컴파일 시 타입을 알아야 함 | 실행 시에 다른 타입을 끼워 넣기 쉬움 |

한 줄로 줄이면 **"타입이 컴파일 시 정해지면 제네릭, 실행 시 달라지면 트레이트 객체"** 입니다.

## 같은 일을 두 방식으로 작성하기

```rust
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

struct Circle(f64);
struct Rect(f64, f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14 * self.0 * self.0
    }
    fn name(&self) -> String {
        "원".to_string()
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
    fn name(&self) -> String {
        "사각형".to_string()
    }
}

// 1. 제네릭 바운드
fn describe_generic<T: Shape>(s: &T) -> String {
    format!("{} 넓이 {:.1}", s.name(), s.area())
}

// 2. impl Trait 문법 (1과 같은 의미의 축약형)
fn describe_impl(s: &impl Shape) -> String {
    format!("{} 넓이 {:.1}", s.name(), s.area())
}

// 3. 트레이트 객체
fn describe_dyn(s: &dyn Shape) -> String {
    format!("{} 넓이 {:.1}", s.name(), s.area())
}

fn main() {
    let c = Circle(2.0);
    let r = Rect(3.0, 4.0);

    println!("{}", describe_generic(&c));
    println!("{}", describe_impl(&r));
    println!("{}", describe_dyn(&c));
    println!("{}", describe_dyn(&r));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three_forms_agree() {
        let c = Circle(1.0);
        assert_eq!(describe_generic(&c), describe_impl(&c));
        assert_eq!(describe_impl(&c), describe_dyn(&c));
    }
}
```

호출하는 쪽에서는 세 함수가 똑같이 보입니다. 차이는 컴파일 결과에 있습니다.

- `describe_generic::<Circle>`과 `describe_generic::<Rect>`처럼 **타입별로 함수가 따로 생성**됩니다(단형화).
- `describe_dyn`은 **함수가 하나**이고, 매 호출마다 `&dyn Shape` 안의 vtable로 `area`와 `name`을 찾아 호출합니다.

## 정적 디스패치와 동적 디스패치

**정적 디스패치**는 컴파일러가 호출할 함수를 알고 있어 직접 호출(또는 인라인)합니다. **동적 디스패치**는 값과 함께 전달된 vtable(가상 함수 표)에서 함수 주소를 찾아 간접 호출합니다.

`&dyn Shape`는 **뚱뚱한 포인터(fat pointer)** 로, 포인터 두 개로 이루어집니다.

1. 데이터를 가리키는 포인터
2. 그 타입의 vtable(메서드 주소, 크기, 정렬, `Drop` 정보)을 가리키는 포인터

```rust
use std::mem::size_of;

trait Shape {
    fn area(&self) -> f64;
}

struct Circle(f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14 * self.0 * self.0
    }
}

fn main() {
    println!("&Circle      : {} 바이트", size_of::<&Circle>());
    println!("&dyn Shape   : {} 바이트", size_of::<&dyn Shape>());
    println!("Box<dyn Shape>: {} 바이트", size_of::<Box<dyn Shape>>());
    assert_eq!(size_of::<&dyn Shape>(), 2 * size_of::<usize>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fat_pointer_is_two_words() {
        assert_eq!(size_of::<&dyn Shape>(), 2 * size_of::<usize>());
        assert_eq!(size_of::<&Circle>(), size_of::<usize>());
    }
}
```

64비트 환경에서 `&Circle`은 8바이트, `&dyn Shape`와 `Box<dyn Shape>`는 16바이트입니다. 동적 디스패치의 비용은 이 포인터 하나 더, 그리고 간접 호출입니다. 보통 큰 문제는 아니지만 아주 뜨거운 루프에서는 인라인 불가가 성능 차이로 나타납니다.

## 서로 다른 타입을 한 컬렉션에 담기

여기가 두 방식의 가장 큰 차이입니다. `Vec<T>`의 모든 원소는 **같은 타입 `T`** 여야 하므로, 제네릭만으로는 원, 사각형을 한 `Vec`에 담을 수 없습니다.

```rust,ignore
fn main() {
    let shapes = vec![Circle(1.0), Rect(2.0, 3.0)]; // 에러: 원소 타입이 다름
}
```

```text
error[E0308]: mismatched types
  expected `Circle`, found `Rect`
```

트레이트 객체를 쓰면 해결됩니다. 크기가 제각각이므로 `Box`로 힙에 두고 포인터(고정 크기)를 담습니다.

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Circle(f64);
struct Rect(f64, f64);
struct Triangle(f64, f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14 * self.0 * self.0
    }
}
impl Shape for Rect {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
}
impl Shape for Triangle {
    fn area(&self) -> f64 {
        0.5 * self.0 * self.1
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle(1.0)),
        Box::new(Rect(2.0, 3.0)),
        Box::new(Triangle(4.0, 5.0)),
    ];
    println!("{:.2}", total_area(&shapes));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_mixed_shapes() {
        let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Rect(2.0, 3.0)), Box::new(Triangle(4.0, 5.0))];
        assert_eq!(total_area(&shapes), 16.0);
    }
}
```

`Vec<Box<dyn Shape>>`는 실행 중에 원소를 추가·제거해도 되고(타입이 달라도), 나중에 새 도형 타입이 생겨도 이 코드는 고치지 않습니다. 단, **원소 타입이 정해진 개수의 후보뿐이라면** 아래처럼 `enum`이 더 빠르고 단순할 수 있습니다.

```rust
enum AnyShape {
    Circle(f64),
    Rect(f64, f64),
}

impl AnyShape {
    fn area(&self) -> f64 {
        match self {
            AnyShape::Circle(r) => 3.14 * r * r,
            AnyShape::Rect(w, h) => w * h,
        }
    }
}

fn main() {
    let shapes = vec![AnyShape::Circle(1.0), AnyShape::Rect(2.0, 3.0)];
    let total: f64 = shapes.iter().map(AnyShape::area).sum();
    println!("{total:.2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_dispatch() {
        assert_eq!(AnyShape::Rect(2.0, 3.0).area(), 6.0);
    }
}
```

| 방식 | 새 타입 추가 | 새 동작 추가 | 힙 할당 |
| --- | --- | --- | --- |
| `enum` | `enum`과 모든 `match` 수정 | 메서드 하나 추가로 쉬움 | 불필요 |
| `dyn Trait` | 구조체와 `impl`만 추가하면 됨(기존 코드 불변) | 트레이트와 모든 구현을 수정 | 보통 `Box` |

타입 집합이 **닫혀 있으면 `enum`**, **열려 있으면 `dyn Trait`** 이 어울립니다.

## 객체 안전성

모든 트레이트를 `dyn`으로 쓸 수 있는 것은 아닙니다. vtable로 호출하려면 메서드의 모양이 컴파일 시 고정되어야 합니다. 다음 중 하나라도 해당하면 트레이트는 **객체 안전하지 않습니다**.

- 메서드가 `Self`를 반환한다(`fn dup(&self) -> Self`)
- 메서드에 **타입 매개변수**가 있다(`fn visit<T>(&self, t: T)`)
- 연관 함수에 `self`가 없다(`fn new() -> Self`)
- 트레이트가 `Sized`를 요구한다(`trait X: Sized`)

```rust,ignore
trait Duplicate {
    fn dup(&self) -> Self;
}

fn main() {
    let v: Vec<Box<dyn Duplicate>> = Vec::new(); // 에러
}
```

```text
error[E0038]: the trait `Duplicate` is not dyn compatible
  = note: method `dup` references the `Self` type in its return type
```

해결책은 둘입니다.

**1. 문제되는 메서드에 `where Self: Sized`를 붙입니다.** 그 메서드는 `dyn`에서 호출할 수 없게 되지만 트레이트 자체는 객체 안전해집니다.

```rust
trait Shape {
    fn area(&self) -> f64;
    // dyn Shape에서는 제외, 구체 타입에서만 호출 가능
    fn scaled(&self, k: f64) -> Self
    where
        Self: Sized;
}

struct Square(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn scaled(&self, k: f64) -> Self {
        Square(self.0 * k)
    }
}

fn main() {
    let sq = Square(2.0);
    let big = sq.scaled(3.0); // 구체 타입이라 호출 가능
    let boxed: Box<dyn Shape> = Box::new(big);
    println!("{}", boxed.area());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_then_boxed() {
        let b: Box<dyn Shape> = Box::new(Square(1.0).scaled(2.0));
        assert_eq!(b.area(), 4.0);
    }
}
```

**2. `Self`를 반환하는 대신 `Box<dyn Trait>`를 반환하는 복제 메서드를 둡니다.** 트레이트 객체를 복제하는 흔한 패턴입니다.

```rust
trait Shape {
    fn area(&self) -> f64;
    fn clone_box(&self) -> Box<dyn Shape>;
}

#[derive(Clone)]
struct Circle(f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0
    }
    fn clone_box(&self) -> Box<dyn Shape> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn Shape> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

fn main() {
    let a: Box<dyn Shape> = Box::new(Circle(1.0));
    let b = a.clone();
    println!("{} {}", a.area(), b.area());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxed_trait_object_clones() {
        let a: Box<dyn Shape> = Box::new(Circle(2.0));
        assert_eq!(a.clone().area(), a.area());
    }
}
```

반대로 제네릭 바운드에는 이런 제약이 없습니다. `T: Duplicate`는 문제없이 컴파일됩니다.

## 반환 타입: impl Trait와 Box<dyn Trait>

함수가 "어떤 `Shape`"를 반환할 때도 두 방식이 갈립니다.

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Circle(f64);
struct Rect(f64, f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14 * self.0 * self.0
    }
}
impl Shape for Rect {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
}

// 항상 같은 타입 하나를 반환하면 impl Trait (힙 할당 없음)
fn unit_circle() -> impl Shape {
    Circle(1.0)
}

// 조건에 따라 다른 타입을 반환하면 Box<dyn Trait>
fn make(kind: &str) -> Box<dyn Shape> {
    match kind {
        "circle" => Box::new(Circle(1.0)),
        _ => Box::new(Rect(1.0, 2.0)),
    }
}

fn main() {
    println!("{}", unit_circle().area());
    println!("{}", make("circle").area());
    println!("{}", make("rect").area());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_by_kind() {
        assert_eq!(make("rect").area(), 2.0);
        assert!(unit_circle().area() > 3.0);
    }
}
```

`-> impl Shape`는 호출자에게 구체 타입을 숨길 뿐 **실제로는 한 가지 타입**이어야 합니다. 분기마다 다른 타입을 반환하려 하면 에러입니다.

```rust,ignore
fn make(kind: &str) -> impl Shape {
    if kind == "circle" {
        Circle(1.0)
    } else {
        Rect(1.0, 2.0) // 에러: `if` and `else` have incompatible types
    }
}
```

이럴 때는 위의 `Box<dyn Shape>` 버전을 씁니다. 클로저와 이터레이터도 마찬가지로 단일 타입이면 `impl Fn`, `impl Iterator`, 여러 종류를 섞으면 `Box<dyn Fn>`, `Box<dyn Iterator>`를 씁니다.

## 비용 비교: 정적 파이프라인과 동적 파이프라인

같은 처리를 두 방식으로 구현해 구조 차이를 비교합니다.

```rust
trait Step {
    fn apply(&self, x: i64) -> i64;
}

struct Add(i64);
struct Mul(i64);

impl Step for Add {
    fn apply(&self, x: i64) -> i64 {
        x + self.0
    }
}
impl Step for Mul {
    fn apply(&self, x: i64) -> i64 {
        x * self.0
    }
}

// 정적: 단계의 타입이 컴파일 시 고정. 호출이 인라인되어 가장 빠름
struct Pair<A: Step, B: Step>(A, B);

impl<A: Step, B: Step> Step for Pair<A, B> {
    fn apply(&self, x: i64) -> i64 {
        self.1.apply(self.0.apply(x))
    }
}

// 동적: 단계 목록을 실행 중에 구성 가능
struct Pipeline(Vec<Box<dyn Step>>);

impl Pipeline {
    fn run(&self, x: i64) -> i64 {
        self.0.iter().fold(x, |acc, s| s.apply(acc))
    }
}

fn main() {
    let fixed = Pair(Add(1), Mul(10));
    println!("정적: {}", fixed.apply(4));

    let mut steps: Vec<Box<dyn Step>> = Vec::new();
    for arg in ["add:1", "mul:10"] {
        let (op, n) = arg.split_once(':').unwrap();
        let n: i64 = n.parse().unwrap();
        match op {
            "add" => steps.push(Box::new(Add(n))),
            _ => steps.push(Box::new(Mul(n))),
        }
    }
    println!("동적: {}", Pipeline(steps).run(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_pipelines_match() {
        let fixed = Pair(Add(1), Mul(10));
        let dynamic = Pipeline(vec![Box::new(Add(1)), Box::new(Mul(10))]);
        assert_eq!(fixed.apply(4), 50);
        assert_eq!(dynamic.run(4), 50);
    }
}
```

두 구현의 결과는 같지만 성격이 다릅니다. `Pair`는 구성이 **프로그램에 박혀** 있어 컴파일러가 `apply` 호출을 합쳐 최적화할 수 있고, `Pipeline`은 문자열 설정처럼 **실행 시 정해지는 구성**을 받을 수 있습니다. 설정 파일이나 사용자 입력으로 단계를 바꿔야 한다면 `dyn`이 필요합니다.

## 실전 예제: 플러그인 레지스트리

이름으로 플러그인을 찾아 실행하는 구조는 전형적인 트레이트 객체 사용처입니다. 어떤 플러그인이 있을지 컴파일 시 모르기 때문입니다.

```rust
use std::collections::HashMap;

trait Plugin {
    fn name(&self) -> &str;
    fn run(&self, input: &str) -> String;
}

struct Upper;
struct Reverse;
struct Repeat(usize);

impl Plugin for Upper {
    fn name(&self) -> &str {
        "upper"
    }
    fn run(&self, input: &str) -> String {
        input.to_uppercase()
    }
}

impl Plugin for Reverse {
    fn name(&self) -> &str {
        "reverse"
    }
    fn run(&self, input: &str) -> String {
        input.chars().rev().collect()
    }
}

impl Plugin for Repeat {
    fn name(&self) -> &str {
        "repeat"
    }
    fn run(&self, input: &str) -> String {
        input.repeat(self.0)
    }
}

#[derive(Default)]
struct Registry {
    plugins: HashMap<String, Box<dyn Plugin>>,
}

impl Registry {
    // 등록 함수는 제네릭으로 받아 박싱한다: 호출은 편하고 저장은 동적
    fn register<P: Plugin + 'static>(&mut self, plugin: P) {
        self.plugins.insert(plugin.name().to_string(), Box::new(plugin));
    }

    fn run(&self, name: &str, input: &str) -> Option<String> {
        self.plugins.get(name).map(|p| p.run(input))
    }
}

fn main() {
    let mut reg = Registry::default();
    reg.register(Upper);
    reg.register(Reverse);
    reg.register(Repeat(2));

    println!("{:?}", reg.run("upper", "rust"));
    println!("{:?}", reg.run("reverse", "rust"));
    println!("{:?}", reg.run("repeat", "ab"));
    println!("{:?}", reg.run("missing", "x"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_dispatches_by_name() {
        let mut reg = Registry::default();
        reg.register(Reverse);
        assert_eq!(reg.run("reverse", "abc"), Some("cba".to_string()));
        assert_eq!(reg.run("nope", "abc"), None);
    }
}
```

주목할 점은 `register`입니다. **받을 때는 제네릭(`P: Plugin + 'static`)** 으로 받아 호출을 편하게 하고, **저장할 때는 `Box<dyn Plugin>`** 으로 지웁니다. 두 방식을 함께 쓰는 것이 실전에서 가장 흔한 형태입니다. `'static` 바운드는 박스에 담긴 값이 참조를 빌려 쓰지 않는다는 뜻입니다.

## 선택 기준

다음 질문으로 결정하세요.

1. **여러 종류를 한 컬렉션에 섞어 담아야 하나?** → `dyn Trait`
2. **실행 중(설정, 플러그인, 사용자 입력)에 어떤 타입인지 정해지나?** → `dyn Trait`
3. **타입이 컴파일 시 하나로 정해지고 성능이 중요한가?** → 제네릭
4. **트레이트에 제네릭 메서드나 `Self` 반환이 필요한가?** → 제네릭(또는 `where Self: Sized`)
5. **후보 타입이 몇 개로 고정되어 있나?** → `enum`
6. **코드 크기(바이너리)가 걱정인가, 컴파일 시간이 길어졌나?** → `dyn`이 단형화 폭발을 줄여 줌

| 상황 | 추천 |
| --- | --- |
| 수학·알고리즘 라이브러리, 이터레이터 어댑터 | 제네릭 |
| GUI 위젯 트리, 플러그인, 이벤트 핸들러 목록 | `Box<dyn Trait>` |
| 함수 인자로 "무언가 구현한 것" | `impl Trait` 또는 `&dyn Trait` |
| 한 함수가 서로 다른 구현체를 분기해 반환 | `Box<dyn Trait>` |
| 닫힌 상태 집합(명령, 토큰) | `enum` |
| 라이브러리 공개 API | 호출자가 제네릭을 선호하면 제네릭, 구현 숨기기·바이너리 크기엔 `dyn` |

## 흔한 컴파일 에러

| 에러 | 원인 | 해결 |
| --- | --- | --- |
| E0038 trait is not dyn compatible | `Self` 반환, 제네릭 메서드 등 | `where Self: Sized`, `clone_box` 패턴, 제네릭 사용 |
| E0277 size cannot be known (`dyn Trait`) | `dyn Trait`를 값으로 직접 사용(`let x: dyn Shape`) | `&dyn`, `Box<dyn>`로 감싸기 |
| E0308 `if`/`match` arms have incompatible types | `impl Trait` 반환에서 분기마다 타입이 다름 | `Box<dyn Trait>` |
| E0310 the parameter type may not live long enough | `Box<dyn Trait>`에 넣을 `P`에 `'static`이 없음 | `P: Trait + 'static` |
| E0599 method not found on `dyn Trait` | `Sized` 전용 메서드 호출 | 구체 타입에서 호출하거나 설계 변경 |

```rust,ignore
trait Shape {
    fn area(&self) -> f64;
}

fn main() {
    let s: dyn Shape = Circle(1.0); // 에러: size cannot be known at compilation time
}
```

팁:

- 처음에는 **제네릭**으로 시작하고, 이종 컬렉션이나 실행 중 선택이 필요해질 때 `dyn`으로 바꾸는 순서가 좋습니다.
- `&dyn Trait`와 `Box<dyn Trait>`의 호출 비용 차이는 거의 없습니다. 힙 소유가 필요한지가 선택 기준입니다.
- `dyn Trait + Send`처럼 `Send`, `Sync`를 덧붙여 스레드 간 이동 가능한 트레이트 객체를 만들 수 있습니다(`Box<dyn Fn() + Send + 'static>`).
- 객체 안전하지 않은 트레이트를 외부에 공개할 때는 문서에 "제네릭으로만 사용 가능"이라고 적어 두면 사용자의 혼란이 줄어듭니다.

## 참고 자료

- [The Rust Book: Using Trait Objects That Allow for Values of Different Types](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [The Rust Book: Traits as Parameters](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Rust Reference: Trait objects](https://doc.rust-lang.org/reference/types/trait-object.html)
- [Rust Reference: Dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
