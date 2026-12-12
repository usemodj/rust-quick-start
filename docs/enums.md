# 열거형과 패턴 매칭

열거형(enum)은 "여러 가능한 형태 중 정확히 하나"를 표현하는 타입이며, 각 변형(variant)이 서로 다른 데이터를 담을 수 있습니다. 여기에 `match`, `if let`, `while let` 같은 패턴 매칭이 결합되면 상태와 분기를 안전하고 간결하게 표현할 수 있습니다. 표준 라이브러리의 `Option<T>`와 `Result<T, E>`도 열거형입니다.

## 열거형 정의

변형은 데이터 없이, 튜플 형태로, 구조체 형태로 정의할 수 있습니다.

| 변형 형태 | 예 |
| --- | --- |
| 유닛 | `Quit` |
| 튜플 | `Write(String)` |
| 구조체 | `Move { x: i32, y: i32 }` |

하나의 열거형 타입 안에 서로 다른 모양의 데이터를 담을 수 있다는 점이 C의 열거형과 다릅니다. 열거형 값의 크기는 가장 큰 변형과 구분용 태그(discriminant)로 결정됩니다. 구조체처럼 `impl`로 메서드를 붙일 수 있습니다.

## Option 열거형

Rust에는 null이 없습니다. 값이 없을 수 있음을 `Option<T>`(`Some(T)` 또는 `None`)로 표현하고, 컴파일러가 `None` 처리를 강제합니다. `Option<i32>`는 `i32`와 다른 타입이므로 더하기 전에 반드시 꺼내야 합니다. 자주 쓰는 메서드는 `map`, `unwrap_or`, `and_then`, `ok_or`, `is_some`입니다.

## match 표현식

`match`는 값을 패턴과 위에서부터 차례로 비교하고, 맞는 팔(arm)의 식이 결과가 됩니다.

- 모든 경우를 다뤄야 한다(**exhaustive**). 빠뜨리면 컴파일 오류가 난다.
- 나머지는 `_` 또는 이름 붙은 변수로 받는다.
- `|`로 여러 패턴을, `1..=5`로 범위를, `x if x > 0`으로 가드를 쓸 수 있다.
- `name @ pattern`으로 값을 변수에 바인딩하면서 검사한다.
- 구조 분해로 변형 안의 데이터를 꺼낸다.
- 열거형에 변형을 추가하면 `_` 없이 쓴 모든 `match`에서 컴파일 오류가 나므로, 누락된 처리를 쉽게 찾을 수 있다.

## if let과 while let, let else

하나의 패턴만 관심 있을 때는 `match` 대신 간결한 문법을 씁니다.

| 문법 | 용도 |
| --- | --- |
| `if let Some(x) = opt { ... }` | 한 패턴만 처리 |
| `while let Some(x) = stack.pop() { ... }` | 패턴이 맞는 동안 반복 |
| `let Some(x) = opt else { return; };` | 맞지 않으면 빠져나가기 |
| `matches!(v, Pattern)` | 불리언만 필요할 때 |

## 흔한 함정

- `_` 와일드카드를 남발하면 새 변형이 추가되어도 컴파일러가 알려 주지 않는다.
- 패턴에서 `String` 필드를 값으로 꺼내면 이동되므로, `ref`나 참조(`&value`)로 매칭한다.
- 새 변수 이름을 패턴에 쓰면 상수와 비교하는 것이 아니라 **새 바인딩**이 만들어져 항상 일치한다.
- 가드가 있는 팔은 철저성 검사에서 완전한 패턴으로 인정되지 않는다.
- `unwrap`은 `None`에서 패닉이 나므로 실서비스 코드에서는 `match`, `?`, `unwrap_or`를 선호한다.

## 완전한 예제

```rust
#[derive(Debug, PartialEq)]
enum Shape {
    Circle { radius: f64 },
    Rect { w: f64, h: f64 },
    Triangle(f64, f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rect { w, h } => w * h,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        }
    }
}

fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "음수",
        0 => "영",
        x if x % 2 == 0 => "양의 짝수",
        _ => "양의 홀수",
    }
}

fn main() {
    let shapes = [
        Shape::Circle { radius: 1.0 },
        Shape::Rect { w: 2.0, h: 3.0 },
        Shape::Triangle(3.0, 4.0, 5.0),
    ];
    for s in &shapes {
        println!("{s:?} 넓이 = {:.2}", s.area());
    }
    for n in [-3, 0, 4, 7] {
        println!("{n} => {}", classify(n));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_area() {
        assert_eq!(Shape::Rect { w: 2.0, h: 3.0 }.area(), 6.0);
    }

    #[test]
    fn triangle_area() {
        assert!((Shape::Triangle(3.0, 4.0, 5.0).area() - 6.0).abs() < 1e-9);
    }

    #[test]
    fn classify_all_branches() {
        assert_eq!(classify(-5), "음수");
        assert_eq!(classify(0), "영");
        assert_eq!(classify(8), "양의 짝수");
        assert_eq!(classify(9), "양의 홀수");
    }
}
```

## Option과 상태 머신 예제

열거형으로 상태를 표현하고, 상태 전이를 `match`로 작성하면 불가능한 상태를 타입으로 막을 수 있습니다.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    fn next(self) -> Light {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
        }
    }

    fn seconds(self) -> u32 {
        match self {
            Light::Red => 30,
            Light::Green => 25,
            Light::Yellow => 5,
        }
    }
}

fn parse_light(s: &str) -> Option<Light> {
    match s {
        "red" => Some(Light::Red),
        "green" => Some(Light::Green),
        "yellow" => Some(Light::Yellow),
        _ => None,
    }
}

fn main() {
    let mut light = Light::Red;
    for _ in 0..4 {
        println!("{light:?} ({}s)", light.seconds());
        light = light.next();
    }
    if let Some(l) = parse_light("green") {
        println!("파싱 성공: {l:?}");
    }
    let label = parse_light("blue").map(|l| l.seconds()).unwrap_or(0);
    println!("blue => {label}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_returns_to_start() {
        let l = Light::Red.next().next().next();
        assert_eq!(l, Light::Red);
    }

    #[test]
    fn parse_known_and_unknown() {
        assert_eq!(parse_light("yellow"), Some(Light::Yellow));
        assert_eq!(parse_light("blue"), None);
    }

    #[test]
    fn matches_macro() {
        assert!(matches!(parse_light("red"), Some(Light::Red)));
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 enums.rs
.\enums.exe
rustc --edition=2024 --test enums.rs
.\enums.exe
```

## 참고 자료

- [The Rust Book - Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)
- [The Rust Book - Patterns and Matching](https://doc.rust-lang.org/book/ch19-00-patterns.html)
- [Rust By Example - Enums](https://doc.rust-lang.org/rust-by-example/custom_types/enum.html)
- [std::option::Option](https://doc.rust-lang.org/std/option/enum.Option.html)
