# 부록 B. 연산자와 기호

Rust의 연산자와 기호는 대부분 트레이트로 정의되어 있어, 내 타입에도 `impl`로 연산자를 지원할 수 있습니다. 이 부록은 자주 쓰는 연산자, 우선순위, 그리고 기호가 가진 여러 의미를 한눈에 정리합니다.

## 산술·비교·논리 연산자

| 연산자 | 의미 | 오버로딩 트레이트 |
| --- | --- | --- |
| `+` `-` `*` `/` `%` | 산술 | `Add` `Sub` `Mul` `Div` `Rem` |
| `-x` | 부호 반전 | `Neg` |
| `!x` | 논리/비트 부정 | `Not` |
| `+=` `-=` 등 | 복합 대입 | `AddAssign` 등 |
| `==` `!=` | 동등 비교 | `PartialEq` |
| `<` `>` `<=` `>=` | 순서 비교 | `PartialOrd` |
| `&&` 와 `||` | 단락 평가 논리 연산 | 오버로딩 불가 |
| `&` `^` `<<` `>>` 와 파이프 | 비트 연산 | `BitAnd` `BitOr` `BitXor` `Shl` `Shr` |
| `[]` | 인덱싱 | `Index`, `IndexMut` |
| `*x` | 역참조 | `Deref`, `DerefMut` |

## 기호의 다양한 의미

| 기호 | 쓰임 |
| --- | --- |
| `&` / `&mut` | 불변/가변 참조 |
| `*` | 역참조, 원시 포인터 타입 |
| `?` | 오류 전파 |
| `::` | 경로 구분 |
| `->` | 함수 반환 타입 |
| `=>` | `match` 팔 |
| `..` / `..=` | 범위(끝 제외 / 끝 포함), 구조체 갱신, 패턴의 나머지 |
| `_` | 무시 패턴, 타입 추론 자리 |
| `'a` | 라이프타임 |
| `#[...]` | 속성 |
| `!` | 매크로 호출(`println!`), never 타입 |
| 세로선 쌍 | 클로저 매개변수 구분 (`move` 가능) |
| `@` | 패턴 바인딩 (`n @ 1..=5`) |
| `as` | 타입 캐스팅 |

## 우선순위 (높은 순)

- 메서드 호출, 필드 접근, 함수 호출, 인덱싱, `?`
- 단항 `-` `*` `!` `&` `&mut`
- `as`
- `*` `/` `%`
- `+` `-`
- `<<` `>>`
- `&` 그다음 `^` 그다음 `|`
- `==` `!=` `<` `>` `<=` `>=` (결합 불가)
- `&&` 그다음 `||`
- `..` `..=`
- `=` `+=` 등 (오른쪽 결합)
- `return` `break` 클로저

헷갈리면 괄호를 쓰세요. 비교 연산자는 `a < b < c`처럼 연쇄할 수 없습니다.

## 완전한 예제

`Add`, `Mul`, `Neg`, `Index`, `AddAssign`을 구현한 2차원 벡터입니다.

```rust
use std::ops::{Add, AddAssign, Index, Mul, Neg};

#[derive(Debug, Clone, Copy, PartialEq)]
struct V2 {
    x: i32,
    y: i32,
}

impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        V2 { x: self.x + o.x, y: self.y + o.y }
    }
}

impl Mul<i32> for V2 {
    type Output = V2;
    fn mul(self, k: i32) -> V2 {
        V2 { x: self.x * k, y: self.y * k }
    }
}

impl Neg for V2 {
    type Output = V2;
    fn neg(self) -> V2 {
        V2 { x: -self.x, y: -self.y }
    }
}

impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) {
        self.x += o.x;
        self.y += o.y;
    }
}

impl Index<usize> for V2 {
    type Output = i32;
    fn index(&self, i: usize) -> &i32 {
        match i {
            0 => &self.x,
            1 => &self.y,
            _ => panic!("index out of range"),
        }
    }
}

fn main() {
    let a = V2 { x: 1, y: 2 };
    let mut b = a + V2 { x: 3, y: 4 } * 2;
    b += -a;
    println!("{b:?} {} {}", b[0], b[1]);
    let n = 7;
    let kind = match n {
        x @ 1..=5 => format!("small {x}"),
        x => format!("big {x}"),
    };
    println!("{kind} {}", 10 as f64 / 4.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operators_work() {
        let a = V2 { x: 1, y: 2 };
        assert_eq!(a + a, a * 2);
        assert_eq!(-a, V2 { x: -1, y: -2 });
        let mut c = a;
        c += a;
        assert_eq!(c[0], 2);
        assert_eq!(c[1], 4);
    }

    #[test]
    fn precedence() {
        assert_eq!(1 + 2 * 3, 7);
        assert_eq!(-2i32.pow(2), -4);
        assert_eq!((1 << 2) + 1, 5);
        assert!(true || false && false);
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 appendix_operators.rs -o appendix_operators.exe
.\appendix_operators.exe
rustc --edition=2024 --test appendix_operators.rs -o appendix_operators_test.exe
.\appendix_operators_test.exe
```

## 참고 자료

- [The Rust Book: Appendix B 연산자와 기호](https://doc.rust-lang.org/book/appendix-02-operators.html)
- [Rust Reference: 연산자 표현식](https://doc.rust-lang.org/reference/expressions/operator-expr.html)
- [std::ops 모듈](https://doc.rust-lang.org/std/ops/index.html)
