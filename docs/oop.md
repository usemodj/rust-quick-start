# 객체지향 프로그래밍

Rust는 클래스와 상속을 가진 전통적인 객체지향 언어는 아니지만, **객체(데이터 + 메서드), 캡슐화, 다형성**이라는 객체지향의 핵심 목표를 구조체, `impl`, 트레이트, 트레이트 객체로 달성합니다. 상속 대신 **컴포지션(합성)과 트레이트**를 쓰는 것이 Rust다운 방식입니다. 이 장에서는 객체지향의 특징을 Rust에 대응시켜 보고, 캡슐화, 상속 대체 기법, 다형성(정적/동적 디스패치), 객체 안전성, 그리고 상태 패턴을 객체지향 방식과 타입 상태 방식 두 가지로 구현합니다. 마지막에 도형 그리기와 게시글 상태 관리 실습을 합니다.

## 객체지향의 특징과 Rust

| 특징 | 일반적 의미 | Rust에서의 대응 |
| --- | --- | --- |
| 객체 | 데이터와 동작을 함께 묶은 것 | `struct`/`enum` + `impl` 블록 |
| 캡슐화 | 구현 세부사항을 숨김 | 모듈과 `pub` 가시성, 비공개 필드 |
| 상속 | 부모의 데이터와 동작을 물려받음 | **없음** (트레이트 기본 구현, 컴포지션으로 대체) |
| 다형성 | 여러 타입을 같은 방식으로 다룸 | 제네릭 + 트레이트 바운드, `dyn Trait` |

"Rust는 객체지향 언어인가?"라는 질문의 답은 정의에 따라 다릅니다. 객체가 데이터와 동작을 묶은 것이라면 Rust는 객체지향이고, 구조체가 다른 구조체의 필드와 메서드를 상속받아야 한다면 아닙니다. Rust가 상속을 택하지 않은 이유는 두 가지입니다. 필요 이상으로 많은 코드를 공유하게 되고(부모의 모든 것을 물려받음), 하위 클래스가 부모의 모든 메서드를 가지는 것이 항상 맞지 않아 설계가 경직되기 때문입니다.

## 구조체와 impl로 객체 표현하기

`struct`에 데이터를 두고 `impl`에 메서드를 둡니다. 첫 인자가 `self`, `&self`, `&mut self`인 함수가 메서드이며, `self`가 없는 함수(`new` 등)는 연관 함수입니다.

- `&self`: 읽기만 한다(가장 흔함)
- `&mut self`: 내부 상태를 바꾼다
- `self`: 소유권을 가져가 값을 소비/변환한다(빌더, 상태 전이에서 사용)

## 캡슐화

모듈 밖에서 필드를 직접 만지지 못하게 하고, **공개 메서드로만** 상태를 바꾸게 하면 **불변식(invariant)**을 지킬 수 있습니다. 필드는 기본이 비공개이며 `pub`을 붙여야 공개됩니다. 필드가 하나라도 비공개이면 모듈 밖에서는 구조체 리터럴로 생성할 수 없으므로 `new`와 같은 생성 함수를 제공해야 합니다.

예를 들어 `AveragedCollection`은 값 목록과 평균을 함께 유지하는데, `list`를 외부에서 직접 수정하게 두면 평균이 낡아집니다. 필드를 숨기고 `add`/`remove`에서 평균을 항상 다시 계산하게 하면 내부 표현(합계 캐시, 다른 자료구조)을 바꿔도 외부 코드는 영향을 받지 않습니다.

- 필드는 기본적으로 비공개로 두고 필요한 것만 접근자(getter)로 공개한다.
- `set_` 메서드는 **검증**이 있을 때만 의미가 있다. 검증이 없다면 그냥 `pub` 필드가 낫다.
- `pub(crate)`로 크레이트 내부에만 공개할 수 있다.

## 상속 대신 쓰는 방법

상속이 하던 두 가지 역할은 각각 다른 도구로 대체합니다.

- **코드 재사용**: 트레이트의 **기본 구현**과 **컴포지션**(필드로 다른 타입을 포함하고 메서드를 위임)
- **다형성**: 트레이트와 제네릭 / 트레이트 객체

### 트레이트 기본 구현

트레이트에 기본 구현이 있는 메서드는 구현 타입이 그대로 쓰거나 재정의할 수 있어, 부모 메서드를 물려받고 override하는 것과 비슷한 효과를 냅니다. 단, 기본 구현은 **데이터 필드를 가질 수 없고** 다른 트레이트 메서드를 통해서만 상태에 접근합니다. 또한 재정의한 메서드 안에서 기본 구현을 호출하는 문법은 없습니다.

### 컴포지션

"A는 B다(is-a)" 대신 "A는 B를 가진다(has-a)"로 모델링합니다. 예를 들어 `Car`가 `Engine`을 필드로 갖고 `start()`를 위임합니다. 컴포지션은 결합도가 낮고 구성 요소를 교체하기 쉬우며, 필요하다면 필드를 `Box<dyn Trait>`로 두어 런타임에 교체할 수도 있습니다.

| 비교 | 상속 | 컴포지션 + 트레이트 |
| --- | --- | --- |
| 관계 | is-a, 강한 결합 | has-a, 느슨한 결합 |
| 재사용 | 부모 구현 전체 | 필요한 부분만 위임/기본 구현 |
| 다중 | 제한적(다이아몬드 문제) | 트레이트는 여러 개 구현 가능 |
| 변경 영향 | 부모 변경이 모든 자식에 영향 | 영향 범위가 작음 |

## 다형성: 제네릭 vs Box<dyn Trait>

같은 트레이트를 쓰는 서로 다른 타입을 다루는 두 가지 방법이 있습니다.

| 항목 | 제네릭 `T: Trait` | 트레이트 객체 `Box<dyn Trait>` |
| --- | --- | --- |
| 디스패치 | **정적**(컴파일 시 단형성화) | **동적**(vtable 조회) |
| 컬렉션 | 한 종류의 타입만 담음 | **서로 다른 타입**을 섞어 담음 |
| 성능 | 인라이닝 가능, 가장 빠름 | 간접 호출 비용, 힙 할당 |
| 바이너리 크기 | 타입마다 코드가 복제됨 | 코드 하나 |
| 타입 정보 | 컴파일 시 알려짐 | 런타임에 지워짐(메서드만 호출 가능) |
| 제약 | 제약이 적음 | **객체 안전성** 필요 |

기준은 단순합니다. 타입이 컴파일 시 정해지고 성능이 중요하면 제네릭, **런타임에 결정되는 이종 컬렉션**이 필요하면 `dyn Trait`입니다. GUI 라이브러리처럼 사용자가 새 컴포넌트 타입을 추가할 수 있어야 한다면 `Vec<Box<dyn Draw>>`가 맞습니다.

## 객체 안전성(object safety)

모든 트레이트를 `dyn`으로 쓸 수 있는 것은 아닙니다. 트레이트 객체로 만들 수 있으려면(**dyn 호환**) 컴파일러가 구체 타입을 모르는 채로 vtable로 메서드를 호출할 수 있어야 합니다. 주요 규칙은 다음과 같습니다.

- 메서드가 `Self`를 **반환하지 않아야** 한다(`fn clone(&self) -> Self`는 불가).
- 메서드에 **제네릭 타입 매개변수**가 없어야 한다(`fn f<T>(&self)`는 불가).
- 연관 함수에 `self`가 없다면 `where Self: Sized`로 제외해야 한다.
- 슈퍼트레이트에 `Sized`를 요구하지 않아야 한다. `Clone`이 `Sized`를 요구하므로 `Box<dyn Clone>`은 만들 수 없다.

```rust,ignore
trait Shape {
    fn area(&self) -> f64;                     // OK
    fn duplicate(&self) -> Self;               // Self 반환: 객체 안전하지 않음
    fn convert<T>(&self, t: T);                // 제네릭 메서드: 객체 안전하지 않음
}
// let s: Box<dyn Shape>;  // 오류: the trait `Shape` is not dyn compatible
```

일부 메서드가 문제라면 `where Self: Sized`를 붙여 그 메서드만 트레이트 객체에서 제외할 수 있습니다.

```rust,ignore
trait Shape {
    fn area(&self) -> f64;
    fn duplicate(&self) -> Self where Self: Sized; // dyn에서는 호출 불가, 트레이트는 객체 안전
}
```

### `where Self: Sized`란?

`where Self: Sized`는 "**이 메서드는 `Self` 타입의 크기가 컴파일 타임에 고정되어 있을 때(`Sized`)만 호출할 수 있다**"는 제약 조건입니다.

- **`Sized`란:** 컴파일 타임에 크기를 아는 타입입니다. `i32`, `String`, 구조체 같은 구체 타입은 모두 `Sized`입니다. 반대로 `dyn Trait`, `str`, `[T]`는 크기를 알 수 없는(unsized) 타입입니다.
- **`Self`란:** 트레이트 안에서 "이 트레이트를 구현하는 실제 타입"입니다. `Square`로 호출하면 `Self = Square`(`Sized`), `Box<dyn Shape>` 안의 값으로 호출하면 `Self = dyn Shape`(unsized)입니다.
- **왜 필요한가:** `fn duplicate(&self) -> Self`는 반환값을 스택에 담으려면 `Self`의 크기를 알아야 합니다. 그런데 `dyn Shape`는 크기를 알 수 없어서 vtable로 부를 수 없으므로, 그런 메서드가 하나라도 있으면 트레이트 전체가 `dyn`으로 쓸 수 없게 됩니다.
- **해결:** 해당 메서드에만 `where Self: Sized`를 붙이면 "이 메서드는 구체 타입에서만 부를 수 있다"고 선언해 **vtable에서 빠집니다.** 그러면 나머지 메서드는 `dyn`으로 그대로 쓸 수 있습니다.

```rust
trait Shape {
    fn area(&self) -> f64;
    fn duplicate(&self) -> Self
    where
        Self: Sized;
    fn describe(&self) -> String {
        format!("넓이 {:.1}", self.area())
    }
}

#[derive(Clone)]
struct Square(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn duplicate(&self) -> Self {
        self.clone()
    }
}

fn main() {
    let sq = Square(2.0);
    let copy = sq.duplicate(); // 구체 타입이므로 Sized: 호출 가능
    println!("{}", copy.describe());

    let boxed: Box<dyn Shape> = Box::new(sq); // 트레이트는 dyn 호환
    println!("{}", boxed.describe()); // dyn으로 호출 가능
    // boxed.duplicate(); // 오류: the `duplicate` method cannot be invoked on a trait object
}

#[test]
fn sized_method_is_excluded_from_dyn_only() {
    let sq = Square(3.0);
    assert_eq!(sq.duplicate().area(), 9.0);
    let boxed: Box<dyn Shape> = Box::new(sq);
    assert_eq!(boxed.describe(), "넓이 9.0");
}
```

```text
넓이 4.0
넓이 4.0
```

- `Square`로 `duplicate()`를 부르는 것은 `Self = Square`라 허용됩니다.
- `Box<dyn Shape>`로 `duplicate()`를 부르면 `the duplicate method cannot be invoked on a trait object` 오류가 납니다. 다만 `area`와 `describe`는 그대로 호출됩니다.
- 이 제약은 메서드 하나에만 걸리며, 트레이트 자체에 `trait Shape: Sized`처럼 붙이면 **모든** `dyn` 사용이 막히므로 주의하세요.
- 같은 방식으로 제네릭 메서드(`fn f<T>(&self) where Self: Sized`)도 `dyn` 호환성을 해치지 않으면서 둘 수 있습니다.

## 상태 패턴

**상태 패턴**은 객체의 내부 상태에 따라 동작이 달라지고, 상태 전이를 상태 객체가 담당하는 디자인 패턴입니다. 게시글(`Post`)을 예로 들면 초안(Draft) → 검토 대기(PendingReview) → 게시됨(Published) 순으로 진행되고, **게시된 후에만 내용이 보여야** 합니다.

### 객체지향 방식

`Post`가 `Option<Box<dyn State>>`를 갖고 요청을 현재 상태 객체에 위임합니다. 각 상태는 `self: Box<Self>`를 받아 **다음 상태를 반환**합니다. `Option`과 `take()`를 쓰는 것은 상태를 옮겨 내기(소유권 이동) 위해서입니다. 장점은 상태가 늘어도 `Post`를 수정할 필요가 없다는 것이고, 단점은 상태 구조체 사이의 결합과 중복 코드(위임 메서드), 그리고 **잘못된 호출이 컴파일이 아닌 런타임에 무시된다**는 점입니다(예: 초안에서 `approve()`는 아무 일도 하지 않음).

### 타입 상태(typestate) 방식

상태를 **서로 다른 타입**으로 표현하면, 상태에 맞지 않는 메서드는 **아예 존재하지 않으므로** 컴파일 오류가 납니다. `DraftPost`에는 `request_review(self) -> PendingPost`만, `PendingPost`에는 `approve(self) -> Post`만 있고, 내용을 읽는 `content()`는 게시된 `Post`에만 있습니다. 상태 전이가 `self`를 소비하므로 이전 상태의 값은 더 사용할 수 없습니다.

| 비교 | OOP 상태 패턴 | 타입 상태 패턴 |
| --- | --- | --- |
| 상태 표현 | 런타임 `Box<dyn State>` | 컴파일 타임 타입 |
| 잘못된 전이 | 런타임에 무시/에러 | **컴파일 오류** |
| 상태 추가 | 상태 구조체만 추가 | 타입과 전이 메서드 추가 |
| 단점 | 위임 코드가 많음 | 호출자가 타입 이름을 바꿔 받아야 함, 이종 컬렉션 불편 |
| 적합한 경우 | 상태가 런타임에 결정될 때 | 프로토콜/빌더처럼 순서가 고정될 때 |

## 흔한 실수

- 상속을 흉내 내려고 `Deref`를 오용한다(`Deref`는 스마트 포인터용).
- 불필요하게 `Box<dyn Trait>`를 쓴다. 타입이 하나뿐이라면 제네릭이 낫다.
- `dyn Trait`에서 `Self`를 반환하는 메서드나 제네릭 메서드를 정의해 객체 안전성을 깬다.
- 모든 필드를 `pub`으로 두어 불변식을 지키지 못한다.
- 상태 패턴에서 `Option<Box<dyn State>>`의 `take()`를 잊어 소유권 오류를 만난다.

## 완전한 예제

캡슐화와 불변식을 지키는 `AveragedCollection`, 컴포지션과 위임, 트레이트 기본 구현을 한 번에 보입니다.

```rust
mod stats {
    pub struct AveragedCollection {
        list: Vec<i32>,
        average: f64,
    }

    impl AveragedCollection {
        pub fn new() -> Self {
            AveragedCollection { list: Vec::new(), average: 0.0 }
        }

        pub fn add(&mut self, value: i32) {
            self.list.push(value);
            self.update_average();
        }

        pub fn remove(&mut self) -> Option<i32> {
            let result = self.list.pop();
            if result.is_some() {
                self.update_average();
            }
            result
        }

        pub fn average(&self) -> f64 {
            self.average
        }

        pub fn len(&self) -> usize {
            self.list.len()
        }

        fn update_average(&mut self) {
            let total: i32 = self.list.iter().sum();
            self.average = if self.list.is_empty() {
                0.0
            } else {
                total as f64 / self.list.len() as f64
            };
        }
    }
}

use stats::AveragedCollection;

trait Engine {
    fn name(&self) -> String;
    fn power(&self) -> u32;
    fn describe(&self) -> String {
        format!("{} ({}마력)", self.name(), self.power())
    }
}

struct Gasoline;
struct Electric {
    kw: u32,
}

impl Engine for Gasoline {
    fn name(&self) -> String {
        "가솔린".into()
    }
    fn power(&self) -> u32 {
        150
    }
}

impl Engine for Electric {
    fn name(&self) -> String {
        "전기".into()
    }
    fn power(&self) -> u32 {
        self.kw * 136 / 100
    }
    fn describe(&self) -> String {
        format!("전기모터 {}kW", self.kw)
    }
}

// 컴포지션: Car는 Engine을 "가지며" 동작을 위임한다
struct Car<E: Engine> {
    model: String,
    engine: E,
}

impl<E: Engine> Car<E> {
    fn new(model: &str, engine: E) -> Self {
        Car { model: model.to_string(), engine }
    }

    fn spec(&self) -> String {
        format!("{}: {}", self.model, self.engine.describe())
    }
}

fn main() {
    let mut c = AveragedCollection::new();
    c.add(10);
    c.add(20);
    c.add(30);
    println!("평균 {} ({}개)", c.average(), c.len());
    c.remove();
    println!("평균 {}", c.average());

    println!("{}", Car::new("A", Gasoline).spec());
    println!("{}", Car::new("B", Electric { kw: 100 }).spec());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn average_stays_consistent() {
        let mut c = AveragedCollection::new();
        assert_eq!(c.average(), 0.0);
        c.add(2);
        c.add(4);
        assert_eq!(c.average(), 3.0);
        assert_eq!(c.remove(), Some(4));
        assert_eq!(c.average(), 2.0);
        c.remove();
        assert_eq!(c.remove(), None);
        assert_eq!(c.average(), 0.0);
    }

    #[test]
    fn default_and_overridden_describe() {
        assert_eq!(Car::new("A", Gasoline).spec(), "A: 가솔린 (150마력)");
        assert_eq!(Car::new("B", Electric { kw: 100 }).spec(), "B: 전기모터 100kW");
        assert_eq!(Electric { kw: 100 }.power(), 136);
    }
}
```

## 제네릭과 Box<dyn Trait> 비교 예제

같은 일을 정적 디스패치와 동적 디스패치로 구현합니다. 제네릭 컨테이너는 한 종류만 담지만, 트레이트 객체 컨테이너는 서로 다른 타입을 섞을 수 있습니다.

```rust
trait Draw {
    fn draw(&self) -> String;
}

struct Button {
    label: String,
}

struct Checkbox {
    checked: bool,
}

impl Draw for Button {
    fn draw(&self) -> String {
        format!("[{}]", self.label)
    }
}

impl Draw for Checkbox {
    fn draw(&self) -> String {
        if self.checked { "[x]".into() } else { "[ ]".into() }
    }
}

// 정적 디스패치: T는 하나의 구체 타입
struct StaticScreen<T: Draw> {
    components: Vec<T>,
}

impl<T: Draw> StaticScreen<T> {
    fn render(&self) -> String {
        self.components.iter().map(|c| c.draw()).collect::<Vec<_>>().join(" ")
    }
}

// 동적 디스패치: 서로 다른 타입을 함께 보관
struct DynScreen {
    components: Vec<Box<dyn Draw>>,
}

impl DynScreen {
    fn render(&self) -> String {
        self.components.iter().map(|c| c.draw()).collect::<Vec<_>>().join(" ")
    }
}

// 제네릭 함수 vs dyn 인자
fn draw_static<T: Draw>(x: &T) -> String {
    x.draw()
}

fn draw_dyn(x: &dyn Draw) -> String {
    x.draw()
}

fn main() {
    let s = StaticScreen {
        components: vec![Button { label: "OK".into() }, Button { label: "취소".into() }],
    };
    println!("{}", s.render());

    let d = DynScreen {
        components: vec![
            Box::new(Button { label: "저장".into() }),
            Box::new(Checkbox { checked: true }),
        ],
    };
    println!("{}", d.render());
    println!("{} {}", draw_static(&Checkbox { checked: false }), draw_dyn(&Button { label: "X".into() }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_screen_homogeneous() {
        let s = StaticScreen { components: vec![Checkbox { checked: true }, Checkbox { checked: false }] };
        assert_eq!(s.render(), "[x] [ ]");
    }

    #[test]
    fn dyn_screen_heterogeneous() {
        let d = DynScreen {
            components: vec![Box::new(Button { label: "a".into() }), Box::new(Checkbox { checked: false })],
        };
        assert_eq!(d.render(), "[a] [ ]");
    }

    #[test]
    fn both_call_styles_match() {
        let b = Button { label: "z".into() };
        assert_eq!(draw_static(&b), draw_dyn(&b));
    }
}
```

## 객체 안전성 예제

`where Self: Sized`로 일부 메서드를 트레이트 객체에서 제외하면 트레이트 전체를 `dyn`으로 쓸 수 있습니다.

```rust
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;

    // Self를 반환하므로 dyn에서는 호출할 수 없지만, Sized 바운드 덕분에 트레이트는 객체 안전하다
    fn scaled(&self, k: f64) -> Self
    where
        Self: Sized;

    // 제네릭 메서드도 마찬가지
    fn compare_with<S: Shape>(&self, other: &S) -> bool
    where
        Self: Sized,
    {
        self.area() > other.area()
    }
}

#[derive(Debug, PartialEq)]
struct Square(f64);

#[derive(Debug, PartialEq)]
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn name(&self) -> String {
        "정사각형".into()
    }
    fn scaled(&self, k: f64) -> Self {
        Square(self.0 * k)
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0
    }
    fn name(&self) -> String {
        "원".into()
    }
    fn scaled(&self, k: f64) -> Self {
        Circle(self.0 * k)
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2.0)), Box::new(Circle(1.0))];
    for s in &shapes {
        println!("{}: {}", s.name(), s.area());
    }
    println!("합계 {}", total_area(&shapes));
    println!("{:?}", Square(1.0).scaled(3.0));
    println!("{}", Square(2.0).compare_with(&Circle(1.0)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trait_object_usable() {
        let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2.0)), Box::new(Circle(1.0))];
        assert_eq!(total_area(&shapes), 7.0);
    }

    #[test]
    fn sized_only_methods_work_on_concrete_types() {
        assert_eq!(Square(1.0).scaled(3.0), Square(3.0));
        assert!(Square(2.0).compare_with(&Circle(1.0)));
        assert!(!Circle(1.0).compare_with(&Square(2.0)));
    }
}
```

## 상태 패턴: 객체지향 방식

`Post`는 상태 객체(`Box<dyn State>`)에 동작을 위임하고, 각 상태가 `self: Box<Self>`로 다음 상태를 돌려줍니다.

```rust
pub struct Post {
    state: Option<Box<dyn State>>,
    content: String,
}

impl Post {
    pub fn new() -> Post {
        Post { state: Some(Box::new(Draft)), content: String::new() }
    }

    pub fn add_text(&mut self, text: &str) {
        // 초안에서만 텍스트 추가를 허용
        if self.state.as_ref().unwrap().can_edit() {
            self.content.push_str(text);
        }
    }

    pub fn content(&self) -> &str {
        self.state.as_ref().unwrap().content(self)
    }

    pub fn status(&self) -> &'static str {
        self.state.as_ref().unwrap().name()
    }

    pub fn request_review(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.request_review());
        }
    }

    pub fn approve(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.approve());
        }
    }

    pub fn reject(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.reject());
        }
    }
}

pub trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn reject(self: Box<Self>) -> Box<dyn State>;
    fn name(&self) -> &'static str;
    fn can_edit(&self) -> bool {
        false
    }
    fn content<'a>(&self, _post: &'a Post) -> &'a str {
        ""
    }
}

struct Draft;
struct PendingReview;
struct Published;

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        Box::new(PendingReview)
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn reject(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn name(&self) -> &'static str {
        "초안"
    }
    fn can_edit(&self) -> bool {
        true
    }
}

impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        Box::new(Published)
    }
    fn reject(self: Box<Self>) -> Box<dyn State> {
        Box::new(Draft)
    }
    fn name(&self) -> &'static str {
        "검토 대기"
    }
}

impl State for Published {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn reject(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn name(&self) -> &'static str {
        "게시됨"
    }
    fn content<'a>(&self, post: &'a Post) -> &'a str {
        &post.content
    }
}

fn main() {
    let mut post = Post::new();
    post.add_text("오늘 점심은 샐러드");
    println!("[{}] '{}'", post.status(), post.content());
    post.request_review();
    println!("[{}] '{}'", post.status(), post.content());
    post.approve();
    println!("[{}] '{}'", post.status(), post.content());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_workflow() {
        let mut post = Post::new();
        post.add_text("hello");
        assert_eq!(post.content(), "");
        post.request_review();
        assert_eq!(post.content(), "");
        post.approve();
        assert_eq!(post.content(), "hello");
        assert_eq!(post.status(), "게시됨");
    }

    #[test]
    fn approve_before_review_is_ignored() {
        let mut post = Post::new();
        post.add_text("x");
        post.approve();
        assert_eq!(post.status(), "초안");
    }

    #[test]
    fn reject_returns_to_draft_and_allows_edit() {
        let mut post = Post::new();
        post.add_text("a");
        post.request_review();
        post.add_text("ignored");
        post.reject();
        post.add_text("b");
        post.request_review();
        post.approve();
        assert_eq!(post.content(), "ab");
    }
}
```

## 상태 패턴: 타입 상태 방식

상태를 타입으로 나눠 **잘못된 순서의 호출을 컴파일 시점에 차단**합니다. 각 전이 메서드는 `self`를 소비합니다.

```rust
pub struct Post {
    content: String,
}

pub struct DraftPost {
    content: String,
}

pub struct PendingReviewPost {
    content: String,
}

impl Post {
    pub fn new() -> DraftPost {
        DraftPost { content: String::new() }
    }

    pub fn content(&self) -> &str {
        &self.content
    }
}

impl DraftPost {
    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }

    pub fn request_review(self) -> PendingReviewPost {
        PendingReviewPost { content: self.content }
    }
}

impl PendingReviewPost {
    pub fn approve(self) -> Post {
        Post { content: self.content }
    }

    pub fn reject(self) -> DraftPost {
        DraftPost { content: self.content }
    }
}

fn main() {
    let mut draft = Post::new();
    draft.add_text("타입으로 표현한 상태");
    let pending = draft.request_review();
    let post = pending.approve();
    println!("{}", post.content());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_workflow() {
        let mut d = Post::new();
        d.add_text("hi");
        let p = d.request_review().approve();
        assert_eq!(p.content(), "hi");
    }

    #[test]
    fn rejected_post_can_be_edited_again() {
        let mut d = Post::new();
        d.add_text("a");
        let mut d = d.request_review().reject();
        d.add_text("b");
        assert_eq!(d.request_review().approve().content(), "ab");
    }
}
```

다음은 이 구조가 막아 주는 코드입니다. 컴파일되지 않습니다.

```rust,ignore
let post = Post::new();           // DraftPost
post.content();                   // 오류: DraftPost에는 content 메서드가 없음
let post = post.request_review(); // PendingReviewPost
post.add_text("x");               // 오류: 검토 대기 중에는 편집 불가
```

## 실습: 도형 그리기

`Shape` 트레이트와 `Vec<Box<dyn Shape>>`로 캔버스에 여러 도형을 그립니다. 사용자가 새 도형을 추가해도 `Canvas`는 수정할 필요가 없습니다.

```rust
use std::fmt::Write;

trait Shape {
    fn area(&self) -> f64;
    fn draw(&self, out: &mut String);
    fn label(&self) -> String {
        format!("면적 {:.1}", self.area())
    }
}

struct Rect {
    w: f64,
    h: f64,
}

struct Circle {
    r: f64,
}

struct Triangle {
    base: f64,
    height: f64,
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
    fn draw(&self, out: &mut String) {
        let _ = writeln!(out, "사각형 {}x{}", self.w, self.h);
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
    fn draw(&self, out: &mut String) {
        let _ = writeln!(out, "원 r={}", self.r);
    }
}

impl Shape for Triangle {
    fn area(&self) -> f64 {
        0.5 * self.base * self.height
    }
    fn draw(&self, out: &mut String) {
        let _ = writeln!(out, "삼각형 {}x{}", self.base, self.height);
    }
    fn label(&self) -> String {
        "삼각형은 특별 라벨".to_string()
    }
}

#[derive(Default)]
struct Canvas {
    shapes: Vec<Box<dyn Shape>>,
}

impl Canvas {
    fn add(&mut self, s: Box<dyn Shape>) -> &mut Self {
        self.shapes.push(s);
        self
    }

    fn render(&self) -> String {
        let mut out = String::new();
        for s in &self.shapes {
            s.draw(&mut out);
        }
        out
    }

    fn total_area(&self) -> f64 {
        self.shapes.iter().map(|s| s.area()).sum()
    }

    fn largest(&self) -> Option<&dyn Shape> {
        self.shapes
            .iter()
            .map(|b| b.as_ref())
            .max_by(|a, b| a.area().partial_cmp(&b.area()).unwrap())
    }
}

fn main() {
    let mut canvas = Canvas::default();
    canvas
        .add(Box::new(Rect { w: 2.0, h: 3.0 }))
        .add(Box::new(Circle { r: 1.0 }))
        .add(Box::new(Triangle { base: 4.0, height: 5.0 }));
    print!("{}", canvas.render());
    println!("전체 면적: {:.2}", canvas.total_area());
    if let Some(s) = canvas.largest() {
        println!("가장 큰 도형: {}", s.label());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_lists_all_shapes() {
        let mut c = Canvas::default();
        c.add(Box::new(Rect { w: 1.0, h: 2.0 })).add(Box::new(Circle { r: 1.0 }));
        assert_eq!(c.render(), "사각형 1x2\n원 r=1\n");
    }

    #[test]
    fn total_and_largest() {
        let mut c = Canvas::default();
        assert!(c.largest().is_none());
        c.add(Box::new(Rect { w: 2.0, h: 3.0 })).add(Box::new(Triangle { base: 4.0, height: 5.0 }));
        assert_eq!(c.total_area(), 16.0);
        assert_eq!(c.largest().unwrap().label(), "삼각형은 특별 라벨");
    }

    #[test]
    fn default_label_uses_area() {
        assert_eq!(Rect { w: 2.0, h: 2.0 }.label(), "면적 4.0");
    }
}
```

## 실습: 게시글 상태 관리 (타입 상태 + 입력 검증)

타입 상태 방식에 검증과 결과 타입(`Result`)을 더해 실무에 가까운 형태로 확장합니다. 빈 글은 검토 요청이 불가능하고, 이때 초안을 되돌려 받습니다.

```rust
#[derive(Debug)]
pub struct DraftPost {
    title: String,
    body: String,
}

#[derive(Debug)]
pub struct PendingPost {
    title: String,
    body: String,
    approvals: u32,
}

#[derive(Debug, PartialEq)]
pub struct PublishedPost {
    title: String,
    body: String,
}

impl DraftPost {
    pub fn new(title: &str) -> Self {
        DraftPost { title: title.to_string(), body: String::new() }
    }

    pub fn write(mut self, text: &str) -> Self {
        self.body.push_str(text);
        self
    }

    // 실패하면 소유권을 되돌려 주어 호출자가 계속 편집할 수 있다
    pub fn submit(self) -> Result<PendingPost, (DraftPost, &'static str)> {
        if self.body.trim().is_empty() {
            Err((self, "본문이 비어 있습니다"))
        } else {
            Ok(PendingPost { title: self.title, body: self.body, approvals: 0 })
        }
    }
}

impl PendingPost {
    const REQUIRED: u32 = 2;

    // 승인이 충분히 모이면 PublishedPost로, 아니면 그대로 반환
    pub fn approve(mut self) -> Result<PublishedPost, PendingPost> {
        self.approvals += 1;
        if self.approvals >= Self::REQUIRED {
            Ok(PublishedPost { title: self.title, body: self.body })
        } else {
            Err(self)
        }
    }
}

impl PublishedPost {
    pub fn render(&self) -> String {
        format!("# {}\n{}", self.title, self.body)
    }
}

fn main() {
    let draft = DraftPost::new("타입 상태").write("컴파일러가 도와줍니다");
    let pending = match draft.submit() {
        Ok(p) => p,
        Err((_, msg)) => {
            println!("{}", msg);
            return;
        }
    };
    let pending = match pending.approve() {
        Ok(_) => unreachable!(),
        Err(p) => p,
    };
    match pending.approve() {
        Ok(post) => println!("{}", post.render()),
        Err(_) => println!("아직 승인 부족"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_body_cannot_be_submitted() {
        let err = DraftPost::new("t").write("   ").submit().unwrap_err();
        assert_eq!(err.1, "본문이 비어 있습니다");
        // 반환된 초안을 이어서 편집 가능
        assert!(err.0.write("내용").submit().is_ok());
    }

    #[test]
    fn needs_two_approvals() {
        let pending = DraftPost::new("t").write("b").submit().unwrap();
        let pending = pending.approve().unwrap_err();
        let published = pending.approve().unwrap();
        assert_eq!(published.render(), "# t\nb");
    }
}
```

## 객체지향 심화

비교표, 캡슐화·상속 대체·다형성 심화, 연산자/Drop 트레이트, 전략·커맨드 패턴, 트레이트 객체 컴파일 에러는 별도 페이지 [24-1. 객체지향 심화](/docs/oop-advanced)에서 다룹니다.

## PowerShell에서 테스트

```powershell
rustc --edition=2024 oop.rs
.\oop.exe

rustc --edition=2024 --test oop.rs
.\oop.exe

# 특정 테스트만 실행
.\oop.exe full_workflow
```

## 참고 자료

- [The Rust Book - 객체지향 프로그래밍 특성](https://doc.rust-lang.org/book/ch18-00-oop.html)
- [The Rust Book - 객체지향 언어의 특성](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html)
- [The Rust Book - 트레이트 객체 사용하기](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [The Rust Book - 객체지향 디자인 패턴 구현](https://doc.rust-lang.org/book/ch18-03-oo-design-patterns.html)
- [Rust Reference - dyn 호환 트레이트](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
- [Rust By Example - dyn](https://doc.rust-lang.org/rust-by-example/trait/dyn.html)
- [Rust Design Patterns - Newtype & Typestate](https://rust-unofficial.github.io/patterns/)
