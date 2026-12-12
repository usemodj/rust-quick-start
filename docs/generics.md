# 제네릭(Generics)

제네릭은 **구체적인 타입 대신 타입 매개변수를 사용해 코드를 한 번만 작성**하고, 여러 타입에 재사용하게 해 주는 기능입니다. `Vec<T>`, `Option<T>`, `Result<T, E>`처럼 표준 라이브러리 곳곳에서 이미 쓰고 있습니다. 이 장에서는 제네릭 함수, 구조체, 열거형, `impl` 블록을 작성하는 방법과 Rust가 제네릭을 컴파일 시점에 처리하는 방식인 단형성화(monomorphization)를 살펴봅니다.

## 왜 제네릭이 필요한가

정수 두 개 중 큰 값을 구하는 함수와 실수 두 개 중 큰 값을 구하는 함수는 본문이 똑같고 타입만 다릅니다. 타입마다 함수를 복사해 만들면 버그 수정도 여러 곳에 해야 합니다. 제네릭을 쓰면 다음과 같은 이점이 있습니다.

- 코드 중복이 사라집니다.
- 타입 검사는 그대로 컴파일 시점에 이루어집니다.
- 런타임 비용이 없습니다(단형성화 덕분).

## 제네릭 함수

함수 이름 뒤 `<T>`에 타입 매개변수를 선언하고, 매개변수와 반환값 타입에 `T`를 씁니다. 다만 `T`가 무엇이든 될 수 있으므로, 비교(`>`)처럼 특정 능력이 필요한 연산을 쓰려면 **트레이트 바운드**로 `T`를 제한해야 합니다.

```rust,ignore
fn largest<T>(a: T, b: T) -> T {
    if a > b { a } else { b } // 오류: T에 대해 `>`가 정의되어 있지 않음
}
```

```rust,ignore
fn largest<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b } // OK
}
```

| 표기 | 의미 |
| --- | --- |
| `<T>` | 아무 타입이나 허용 |
| `<T: PartialOrd>` | `PartialOrd`를 구현한 타입만 허용 |
| `<T: Copy + PartialOrd>` | 여러 바운드는 `+`로 연결 |
| `where T: Clone` | 바운드가 길 때 `where` 절로 분리 |

## 제네릭 구조체

구조체 필드 타입에도 `T`를 쓸 수 있습니다. 한 구조체 안의 두 필드가 서로 다른 타입이길 원하면 `T`, `U`처럼 매개변수를 여러 개 둡니다.

```rust,ignore
struct Point<T> { x: T, y: T }
struct Pair<A, B> { first: A, second: B }
```

`Point<T>`에서 `x`와 `y`는 **같은 타입**이어야 합니다. `Point { x: 1, y: 2.5 }`는 컴파일되지 않습니다.

## 제네릭 열거형

표준 라이브러리의 `Option<T>`와 `Result<T, E>`가 대표적인 제네릭 열거형입니다. 직접 정의할 수도 있습니다.

```rust,ignore
enum Option<T> { Some(T), None }
enum Result<T, E> { Ok(T), Err(E) }
```

## 제네릭 메서드와 특수화된 impl

`impl<T> Point<T>`처럼 `impl` 뒤에도 `<T>`를 선언해야 합니다. 이렇게 하면 `Point<T>`의 `T`가 구체 타입이 아니라 타입 매개변수임을 컴파일러가 알 수 있습니다. 반대로 `impl Point<f64>`처럼 특정 타입에만 메서드를 제공할 수도 있습니다.

- `impl<T> Point<T>`: 모든 `T`에 대한 메서드
- `impl Point<f64>`: `f64`일 때만 존재하는 메서드(예: 원점까지의 거리)
- `impl<T: Display> Point<T>`: `Display`를 구현한 `T`에 대해서만 존재

### impl<T> Point<T>와 impl Point<f64> 비교

| 구분 | `impl<T> Point<T>` | `impl Point<f64>` |
| --- | --- | --- |
| 의미 | 모든 `T`에 대한 구현 | `T = f64`인 경우만 구현 |
| `<T>` 선언 | `impl` 뒤에 필요하다. 없으면 `T`라는 구체 타입을 찾으려다 오류가 난다 | 없다. 이미 구체 타입이다 |
| 호출 가능한 타입 | `Point<i32>`, `Point<f64>`, `Point<&str>` 모두 | `Point<f64>`만. `Point<i32>`에서 호출하면 컴파일 오류(E0599) |
| 메서드 안에서 `T`로 할 수 있는 일 | 바운드가 없으면 이동·참조 정도. `+`, `sqrt` 등은 트레이트 바운드가 필요하다 | `f64` 전용 연산(`sqrt`, `powi` 등)을 바로 쓴다 |
| 용도 | `new`, `x()`처럼 타입과 무관한 공통 메서드 | 특정 타입에서만 의미 있는 메서드 |

- **공존 가능**: 같은 타입에 여러 `impl`을 둘 수 있다. 단, `impl<T>`와 `impl Point<f64>`에 **같은 이름의 메서드**를 만들면 범위가 겹쳐 중복 정의 오류(E0592)가 난다. 구체 타입끼리(`Point<f64>`, `Point<i32>`)는 이름이 같아도 된다.
- **중간 단계**: `impl<T: Display> Point<T>`처럼 바운드를 걸면 "그 트레이트를 구현한 `T`만" 허용한다. 숫자 전반을 다루려면 `f64`로 고정하는 대신 `T: Into<f64> + Copy` 같은 바운드를 쓰는 편이 일반적이다.
- **고르는 기준**: 타입과 무관하면 `impl<T>`, 특정 타입에서만 의미가 있으면 `impl Point<f64>`, 조건부 허용이면 `impl<T: ...>`.

## 단형성화와 성능

Rust 컴파일러는 제네릭 코드를 **사용된 구체 타입마다 복사해 전용 함수로 만듭니다**. `largest::<i32>`와 `largest::<f64>`는 컴파일 결과에서 서로 다른 함수입니다. 이 과정을 단형성화라고 합니다.

| 항목 | 장점 | 단점 |
| --- | --- | --- |
| 실행 속도 | 동적 디스패치가 없어 인라이닝 등 최적화가 가능 | - |
| 바이너리 크기 | - | 타입 종류가 많으면 코드가 늘어남 |
| 컴파일 시간 | - | 인스턴스가 많을수록 길어짐 |

그래서 제네릭은 "직접 구체 타입으로 작성한 코드와 같은 속도"를 냅니다. 코드 크기가 문제라면 20~24장에서 배울 트레이트 객체(`dyn Trait`)를 대안으로 고려합니다.

## 흔한 실수

- 바운드를 빠뜨려 `binary operation cannot be applied to type T` 오류를 만난다. 필요한 트레이트를 `T: Trait`로 선언하세요.
- `T`로 값을 받아 두 번 쓰려는데 `Copy`/`Clone`이 없어 이동(move) 오류가 난다. 참조를 받거나 바운드를 추가하세요.
- `impl<T>`의 `<T>`를 빼먹는다.
- 타입을 추론할 수 없을 때는 터보피시(`parse::<i32>()`)나 변수 타입 표기로 알려 줍니다.

## 완전한 예제

제네릭 함수 `largest`, 제네릭 구조체 `Point<T>`, 특수화된 `impl`을 한꺼번에 사용합니다.

```rust
use std::fmt::Display;

fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut iter = items.iter();
    let mut max = *iter.next()?;
    for &item in iter {
        if item > max {
            max = item;
        }
    }
    Some(max)
}

#[derive(Debug, Clone, PartialEq)]
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }

    fn x(&self) -> &T {
        &self.x
    }
}

impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

impl<T: Display> Point<T> {
    fn describe(&self) -> String {
        format!("({}, {})", self.x, self.y)
    }
}

fn main() {
    println!("{:?}", largest(&[3, 9, 4]));
    println!("{:?}", largest(&[1.5, 0.2]));
    println!("{:?}", largest::<char>(&[]));

    let p = Point::new(3.0, 4.0);
    println!("{} 거리 = {}", p.describe(), p.distance_from_origin());
    let q = Point::new("a", "b");
    println!("{} x = {}", q.describe(), q.x());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_works_for_several_types() {
        assert_eq!(largest(&[3, 9, 4]), Some(9));
        assert_eq!(largest(&[1.5, 0.2]), Some(1.5));
        assert_eq!(largest(&['a', 'z', 'c']), Some('z'));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn point_methods() {
        let p = Point::new(3.0, 4.0);
        assert_eq!(p.distance_from_origin(), 5.0);
        assert_eq!(p.describe(), "(3, 4)");
        assert_eq!(*Point::new(1, 2).x(), 1);
    }
}
```

## 두 개의 타입 매개변수: 제네릭 열거형과 `mixup`

타입 매개변수가 여럿인 구조체, 직접 만든 제네릭 열거형, 메서드 자체가 다른 제네릭을 갖는 경우를 보여 줍니다.

```rust
#[derive(Debug, PartialEq)]
struct Pair<A, B> {
    first: A,
    second: B,
}

impl<A, B> Pair<A, B> {
    // 메서드가 자체 타입 매개변수 C, D를 가질 수 있다
    fn mixup<C, D>(self, other: Pair<C, D>) -> Pair<A, D> {
        Pair { first: self.first, second: other.second }
    }

    fn swap(self) -> Pair<B, A> {
        Pair { first: self.second, second: self.first }
    }
}

#[derive(Debug, PartialEq)]
enum Either<L, R> {
    Left(L),
    Right(R),
}

impl<L, R> Either<L, R> {
    fn is_left(&self) -> bool {
        matches!(self, Either::Left(_))
    }
}

fn parse_or_text(s: &str) -> Either<i32, String> {
    match s.parse::<i32>() {
        Ok(n) => Either::Left(n),
        Err(_) => Either::Right(s.to_string()),
    }
}

fn main() {
    let a = Pair { first: 1, second: "one" };
    let b = Pair { first: 2.5, second: 'x' };
    println!("{:?}", a.mixup(b));
    println!("{:?}", Pair { first: 1, second: "z" }.swap());
    println!("{:?}", parse_or_text("42"));
    println!("{:?}", parse_or_text("abc"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixup_takes_first_and_last() {
        let a = Pair { first: 1, second: "one" };
        let b = Pair { first: 2.5, second: 'x' };
        assert_eq!(a.mixup(b), Pair { first: 1, second: 'x' });
    }

    #[test]
    fn swap_exchanges_types() {
        assert_eq!(Pair { first: 1, second: "z" }.swap(), Pair { first: "z", second: 1 });
    }

    #[test]
    fn either_parse() {
        assert!(parse_or_text("7").is_left());
        assert_eq!(parse_or_text("hi"), Either::Right("hi".to_string()));
    }
}
```

## 제네릭 스택

`where` 절과 `Default` 바운드를 함께 사용하는 작은 컨테이너입니다.

```rust
#[derive(Debug, Default)]
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self {
        Stack { items: Vec::new() }
    }
    fn push(&mut self, item: T) {
        self.items.push(item);
    }
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
    fn len(&self) -> usize {
        self.items.len()
    }
}

impl<T> Stack<T>
where
    T: Clone + std::fmt::Debug,
{
    fn peek_cloned(&self) -> Option<T> {
        self.items.last().cloned()
    }
}

fn sum_all<T>(items: &[T]) -> T
where
    T: Copy + Default + std::ops::Add<Output = T>,
{
    items.iter().fold(T::default(), |acc, &x| acc + x)
}

fn main() {
    let mut s = Stack::new();
    s.push(1);
    s.push(2);
    println!("{:?} {}", s.peek_cloned(), s.len());
    println!("{:?}", s.pop());
    println!("{}", sum_all(&[1.5, 2.5]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_push_pop() {
        let mut s: Stack<String> = Stack::new();
        s.push("a".to_string());
        assert_eq!(s.peek_cloned(), Some("a".to_string()));
        assert_eq!(s.pop(), Some("a".to_string()));
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn sum_all_numbers() {
        assert_eq!(sum_all(&[1, 2, 3]), 6);
        assert_eq!(sum_all::<f64>(&[]), 0.0);
    }
}
```

## impl 범위 비교 예제

`impl<T>`, `impl Point<f64>`, `impl Point<i32>`, `impl<T: Display>`, `impl<T: Into<f64> + Copy>`가 각각 어떤 타입에서 호출되는지 한 파일에서 비교한다.

```rust
use std::fmt::Display;

#[derive(Debug, PartialEq)]
struct Point<T> {
    x: T,
    y: T,
}

// 모든 T에서 사용 가능
impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }

    fn x(&self) -> &T {
        &self.x
    }
}

// T = f64일 때만 사용 가능
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// T = i32일 때만 사용 가능. 위 impl과 메서드 이름이 달라야 한다
impl Point<i32> {
    fn manhattan(&self) -> i32 {
        self.x.abs() + self.y.abs()
    }
}

// Display를 구현한 T에서만 사용 가능
impl<T: Display> Point<T> {
    fn show(&self) -> String {
        format!("({}, {})", self.x, self.y)
    }
}

// 숫자 전반을 다루는 일반적인 방법: 바운드로 f64 변환
impl<T: Into<f64> + Copy> Point<T> {
    fn norm(&self) -> f64 {
        let (x, y): (f64, f64) = (self.x.into(), self.y.into());
        (x * x + y * y).sqrt()
    }
}

fn main() {
    let a = Point::new(3.0, 4.0);
    let b = Point::new(3, -4);
    let c = Point::new("가", "나");

    println!("{} {}", a.x(), b.x()); // 모든 T
    println!("{}", a.distance_from_origin()); // f64만
    println!("{}", b.manhattan()); // i32만
    // b.distance_from_origin(); // 오류 E0599: Point<i32>에는 없다
    println!("{} {} {}", a.show(), b.show(), c.show()); // Display
    println!("{} {}", a.norm(), b.norm()); // Into<f64> + Copy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_impl_works_for_any_type() {
        assert_eq!(*Point::new(1, 2).x(), 1);
        assert_eq!(*Point::new("a", "b").x(), "a");
    }

    #[test]
    fn f64_only_impl() {
        assert_eq!(Point::new(3.0, 4.0).distance_from_origin(), 5.0);
    }

    #[test]
    fn i32_only_impl() {
        assert_eq!(Point::new(3, -4).manhattan(), 7);
    }

    #[test]
    fn bounded_impls() {
        assert_eq!(Point::new(1, 2).show(), "(1, 2)");
        assert_eq!(Point::new(3, 4).norm(), 5.0);
        assert_eq!(Point::new(3.0f32, 4.0f32).norm(), 5.0);
    }
}
```

```text
3 3
5
7
(3, 4) (3, -4) (가, 나)
5 5
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 generics.rs
.\generics.exe

rustc --edition=2024 --test generics.rs
.\generics.exe
```

예제를 파일로 저장한 뒤 위 명령으로 실행 파일과 테스트 하니스를 각각 빌드합니다. 테스트 빌드의 출력 파일 이름이 같으므로 순서대로 실행하세요.

## 참고 자료

- [The Rust Book - 제네릭 데이터 타입](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [Rust By Example - Generics](https://doc.rust-lang.org/rust-by-example/generics.html)
- [std::option::Option](https://doc.rust-lang.org/std/option/enum.Option.html)
- [Rust Reference - Generic parameters](https://doc.rust-lang.org/reference/items/generics.html)
