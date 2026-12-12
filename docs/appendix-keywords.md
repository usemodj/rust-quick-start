# 부록 A. 키워드 정리

Rust의 키워드는 언어가 예약한 단어로, 일반 식별자로 쓸 수 없습니다. 이 부록은 키워드를 용도별로 정리합니다. 키워드를 꼭 식별자로 써야 한다면 `r#type`처럼 **raw 식별자** 접두어를 붙입니다.

## 현재 사용 중인 키워드

| 키워드 | 용도 |
| --- | --- |
| `as` | 타입 변환, `use`에서 이름 바꾸기 |
| `async` | 비동기 함수·블록 |
| `await` | Future 완료 대기 |
| `break` | 반복문 탈출 |
| `const` | 상수, `const fn` |
| `continue` | 다음 반복으로 |
| `crate` | 현재 크레이트 루트 |
| `dyn` | 트레이트 객체 |
| `else` | `if`의 대안 분기 |
| `enum` | 열거형 정의 |
| `extern` | 외부 크레이트·FFI |
| `false`, `true` | 불리언 리터럴 |
| `fn` | 함수 정의 |
| `for` | 반복, `impl Trait for Type` |
| `if` | 조건 분기 |
| `impl` | 구현 블록 |
| `in` | `for` 반복 범위 |
| `let` | 변수 바인딩 |
| `loop` | 무한 반복 |
| `match` | 패턴 매칭 |
| `mod` | 모듈 |
| `move` | 소유권을 클로저로 이동 |
| `mut` | 가변 |
| `pub` | 공개 |
| `ref` | 패턴에서 참조로 바인딩 |
| `return` | 함수 반환 |
| `self`, `Self` | 인스턴스, 현재 타입 |
| `static` | 정적 변수 |
| `struct` | 구조체 정의 |
| `super` | 부모 모듈 |
| `trait` | 트레이트 정의 |
| `type` | 타입 별칭, 연관 타입 |
| `unsafe` | 안전하지 않은 코드 |
| `use` | 이름 가져오기 |
| `where` | 트레이트 경계 조건 |
| `while` | 조건 반복 |

## 예약된 키워드

아직 쓰이지 않지만 미래를 위해 예약된 키워드입니다: `abstract`, `become`, `box`, `do`, `final`, `macro`, `override`, `priv`, `typeof`, `unsized`, `virtual`, `yield`, `try`, `gen`.

## 문맥 키워드

특정 위치에서만 의미를 가지므로 식별자로도 쓸 수 있습니다: `union`, `'static`, `macro_rules`, `raw`, `safe`.

## 자주 헷갈리는 점

- `const`는 컴파일 타임 상수이고, `static`은 메모리 주소가 고정된 전역 변수입니다.
- `self`는 메서드의 첫 매개변수, `Self`는 구현 중인 타입 자체입니다.
- `ref`는 패턴 안에서, `&`는 표현식과 타입에서 참조를 만듭니다.
- 2018 에디션부터 `async`, `await`, `dyn`이 키워드입니다. 2024 에디션에서는 `gen`이 예약되었습니다.

## 완전한 예제

여러 키워드를 한 프로그램에서 사용해 봅니다.

```rust
use std::fmt::Display as Show;

const LIMIT: u32 = 3;

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
}

trait Area {
    fn area(&self) -> f64;
}

impl Area for Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => 3.14 * r * r,
            Shape::Rect { w, h } => w * h,
        }
    }
}

fn describe<T>(x: T) -> String
where
    T: Show,
{
    format!("<{x}>")
}

fn r#type() -> &'static str {
    "raw identifier"
}

fn main() {
    let mut n = 0;
    let total = loop {
        n += 1;
        if n == LIMIT {
            break n * 10;
        }
    };
    println!("{total}");
    let shapes: Vec<Box<dyn Area>> = vec![Box::new(Shape::Circle(1.0))];
    for s in &shapes {
        println!("{:.2}", s.area());
    }
    println!("{} {}", describe(5), r#type());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas() {
        assert_eq!(Shape::Rect { w: 2.0, h: 3.0 }.area(), 6.0);
        assert!((Shape::Circle(1.0).area() - 3.14).abs() < 1e-9);
    }

    #[test]
    fn describes_and_raw_ident() {
        assert_eq!(describe("a"), "<a>");
        assert_eq!(r#type(), "raw identifier");
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 appendix_keywords.rs -o appendix_keywords.exe
.\appendix_keywords.exe
rustc --edition=2024 --test appendix_keywords.rs -o appendix_keywords_test.exe
.\appendix_keywords_test.exe
```

## 참고 자료

- [Rust Reference: Keywords](https://doc.rust-lang.org/reference/keywords.html)
- [The Rust Book: Appendix A](https://doc.rust-lang.org/book/appendix-01-keywords.html)
- [Rust by Example: 식별자](https://doc.rust-lang.org/rust-by-example/index.html)
