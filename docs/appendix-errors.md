# 부록 D. 컴파일러 오류 메시지 읽는 법

Rust 컴파일러(`rustc`)의 오류 메시지는 어떤 컴파일러보다 친절한 편입니다. 오류 코드, 위치, 원인, 해결 힌트가 한 번에 제공되기 때문입니다. 이 부록에서는 메시지의 구조를 읽는 법과 자주 만나는 오류를 정리합니다. 메시지는 **맨 위 오류부터** 해결하세요. 뒤의 오류는 앞 오류의 연쇄 결과인 경우가 많습니다.

## 오류 메시지의 구조

```text
error[E0382]: borrow of moved value: `s`
 --> src/main.rs:4:20
  |
2 |     let s = String::from("hi");
  |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
3 |     let t = s;
  |             - value moved here
4 |     println!("{s}");
  |               ^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let t = s.clone();
  |              ++++++++
```

| 부분 | 의미 |
| --- | --- |
| `error[E0382]` | 심각도와 오류 코드 |
| 첫 줄 설명 | 무엇이 잘못되었는가 |
| `--> 파일:줄:열` | 오류 위치 |
| `^^^` | 문제가 되는 코드 범위 |
| `-` 표시와 라벨 | 관련된 다른 위치(이동된 곳 등) |
| `help` / `note` | 해결 제안과 추가 설명 |

## 자세한 설명 보기

오류 코드를 `rustc --explain`에 넘기면 원인과 예제가 나옵니다.

```powershell
rustc --explain E0382
cargo check
cargo clippy
```

## 자주 만나는 오류

| 코드 | 메시지 | 원인과 해결 |
| --- | --- | --- |
| E0382 | use of moved value | 소유권 이동 후 사용. `clone()`하거나 참조를 전달 |
| E0499 | cannot borrow as mutable more than once | 가변 참조 중복. 범위를 줄이거나 구조를 분리 |
| E0502 | cannot borrow as mutable because also borrowed as immutable | 불변 참조가 살아 있는 동안 변경 시도 |
| E0308 | mismatched types | 타입 불일치. 변환이나 반환 타입 확인 |
| E0425 | cannot find value | 오타, 스코프 밖, `use` 누락 |
| E0384 | cannot assign twice to immutable variable | `let mut`로 선언 |
| E0106 | missing lifetime specifier | 참조 반환 시 라이프타임 표기 |
| E0277 | trait bound not satisfied | 필요한 트레이트 미구현 |
| E0599 | no method named | 메서드 없음 또는 트레이트 미가져오기 |
| E0597 | borrowed value does not live long enough | 참조가 원본보다 오래 삼 |

### 예: 타입 불일치

```text
error[E0308]: mismatched types
 --> src/main.rs:2:18
  |
2 |     let n: i32 = "5";
  |            ---   ^^^ expected `i32`, found `&str`
  |            |
  |            expected due to this
```

`"5".parse::<i32>()`처럼 명시적으로 변환해야 합니다.

## 읽는 요령

- 경고(`warning`)도 읽으세요. 미사용 변수나 불필요한 `mut`를 알려 줍니다.
- `help:` 줄의 제안을 그대로 적용해도 되는 경우가 많습니다. `cargo fix`가 일부를 자동 적용합니다.
- 오류가 많으면 첫 번째만 고치고 다시 `cargo check`를 실행합니다.
- 메시지가 길면 `-->` 위치와 `^^^` 라벨만 먼저 보세요.
- 라이프타임 오류는 "누가 누구보다 오래 살아야 하는가"를 그려 보면 풀립니다.

## 완전한 예제

컴파일 오류를 피하는 올바른 패턴 모음입니다. 각 함수 주석은 어떤 오류를 피하는지 설명합니다.

```rust
// E0382를 피함: 소유권을 돌려받거나 참조로 빌린다
fn length(s: &String) -> usize {
    s.len()
}

// E0106를 피함: 라이프타임 명시
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

// E0308을 피함: 명시적 변환
fn parse_num(s: &str) -> Result<i32, std::num::ParseIntError> {
    s.trim().parse::<i32>()
}

// E0502를 피함: 불변 참조의 사용이 끝난 뒤 변경
fn push_len(v: &mut Vec<usize>) {
    let n = v.len();
    v.push(n);
}

fn main() {
    let s = String::from("hello");
    println!("{} {}", length(&s), s);
    println!("{}", longest("ab", "abc"));
    println!("{:?}", parse_num(" 42 "));
    let mut v = vec![];
    push_len(&mut v);
    push_len(&mut v);
    println!("{v:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrow_instead_of_move() {
        let s = String::from("abc");
        assert_eq!(length(&s), 3);
        assert_eq!(s, "abc");
    }

    #[test]
    fn lifetimes_and_conversion() {
        assert_eq!(longest("a", "bb"), "bb");
        assert_eq!(parse_num("7"), Ok(7));
        assert!(parse_num("x").is_err());
    }

    #[test]
    fn mutation_after_read() {
        let mut v = vec![];
        push_len(&mut v);
        push_len(&mut v);
        assert_eq!(v, vec![0, 1]);
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 appendix_errors.rs -o appendix_errors.exe
.\appendix_errors.exe
rustc --edition=2024 --test appendix_errors.rs -o appendix_errors_test.exe
.\appendix_errors_test.exe
rustc --explain E0502
```

## 참고 자료

- [Rust 컴파일러 오류 코드 색인](https://doc.rust-lang.org/error_codes/error-index.html)
- [The Rust Book: 오류 처리](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Rust by Example: 오류 처리](https://doc.rust-lang.org/rust-by-example/error.html)
- [Clippy 린트 목록](https://rust-lang.github.io/rust-clippy/master/index.html)
