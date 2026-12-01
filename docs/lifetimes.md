# 라이프타임(Lifetime)

라이프타임은 **참조가 유효한 범위**를 컴파일러에게 알려 주는 표기입니다. Rust는 댕글링 참조(이미 해제된 값을 가리키는 참조)를 컴파일 시점에 막기 위해 모든 참조에 라이프타임이 있다고 보고 검사합니다. 대부분은 자동으로 추론되므로 직접 적을 일이 많지 않지만, 참조를 반환하거나 구조체에 참조를 담을 때는 명시해야 합니다. 이 장에서는 라이프타임이 필요한 이유, 표기와 생략 규칙, 구조체의 라이프타임, `'static`을 설명합니다.

## 라이프타임이 필요한 이유

다음 코드는 `r`이 가리키는 `x`가 안쪽 블록에서 먼저 사라지기 때문에 컴파일되지 않습니다.

```rust,ignore
fn main() {
    let r;
    {
        let x = 5;
        r = &x;          // 오류: `x` does not live long enough
    }
    println!("{}", r);
}
```

컴파일러의 **빌림 검사기(borrow checker)**는 참조의 범위가 참조 대상의 범위보다 길지 않은지 확인합니다. 함수 경계에서는 호출자가 어떤 값을 넘길지 모르므로, 입력 참조와 출력 참조의 관계를 라이프타임 표기로 알려 줘야 합니다.

```rust,ignore
fn longest(x: &str, y: &str) -> &str {   // 오류: missing lifetime specifier
    if x.len() > y.len() { x } else { y }
}
```

반환값이 `x`에서 왔는지 `y`에서 왔는지 컴파일러가 알 수 없기 때문입니다.

## 라이프타임 표기

라이프타임 매개변수는 작은따옴표로 시작하는 이름(`'a`)이며, 제네릭처럼 `<'a>`로 선언합니다.

```rust,ignore
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str { /* ... */ }
```

이 표기는 "반환 참조는 `x`와 `y` 중 **더 짧은 쪽**의 유효 범위 동안만 유효하다"는 뜻입니다. 표기가 참조의 실제 수명을 늘려 주지는 않습니다. 단지 **관계를 서술**할 뿐입니다.

| 표기 | 의미 |
| --- | --- |
| `&'a T` | 라이프타임 `'a`의 불변 참조 |
| `&'a mut T` | 라이프타임 `'a`의 가변 참조 |
| `<'a, 'b>` | 라이프타임 매개변수 여러 개 |
| `T: 'a` | `T` 안의 모든 참조가 `'a`보다 오래 산다 |
| `'static` | 프로그램 전체 기간 |

## 라이프타임 생략 규칙

자주 쓰는 패턴은 컴파일러가 아래 세 규칙으로 자동 보충합니다.

- 규칙 1: 입력 참조 각각에 서로 다른 라이프타임이 붙는다.
- 규칙 2: 입력 라이프타임이 **하나뿐**이면 그것이 모든 출력에 적용된다.
- 규칙 3: 메서드에서 `&self`나 `&mut self`가 있으면 `self`의 라이프타임이 모든 출력에 적용된다.

규칙을 적용해도 출력 라이프타임이 정해지지 않을 때만 직접 적으면 됩니다. 예를 들어 `fn first_word(s: &str) -> &str`는 규칙 2로 충분합니다.

## 구조체의 라이프타임

구조체가 참조를 필드로 가지면 구조체 정의에 라이프타임을 선언해야 합니다. 의미는 "이 구조체는 참조 대상보다 오래 살 수 없다"입니다.

```rust,ignore
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn level(&self) -> i32 { 3 }               // 반환에 참조 없음
    fn announce(&self, msg: &str) -> &str {    // 규칙 3: self의 라이프타임
        self.part
    }
}
```

참조가 번거롭다면 `String`처럼 **소유 타입**을 필드로 쓰는 것이 더 간단한 해법인 경우가 많습니다.

## 'static

`'static` 참조는 프로그램 끝까지 유효할 수 있는 참조입니다. 문자열 리터럴(`&'static str`)이 대표적이며 바이너리 안에 저장됩니다. 컴파일 오류 메시지가 `'static`을 붙이라고 권하더라도, 먼저 진짜 필요한지(대부분은 아닙니다) 생각해 보세요. 스레드에 넘길 값처럼 `T: 'static`을 요구하는 경우는 "참조를 포함하지 않거나 모두 `'static`"이라는 뜻입니다.

## 흔한 실수

- 지역 변수에 대한 참조를 반환한다. 소유 타입(`String`)으로 반환하세요.
- 라이프타임 표기가 수명을 연장해 줄 것이라고 기대한다. 표기는 검사 규칙을 설명할 뿐입니다.
- 서로 무관한 참조에 같은 `'a`를 붙여 과도하게 제한한다. 필요하면 `'a`, `'b`로 분리하세요.
- `impl<'a> Excerpt<'a>`에서 `<'a>`를 빠뜨린다.

## 완전한 예제

`longest`, 라이프타임을 갖는 구조체 `Excerpt`, 그리고 안쪽 블록으로 수명 관계를 확인하는 예입니다.

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn new(text: &'a str) -> Self {
        Excerpt { part: first_sentence(text) }
    }

    fn part(&self) -> &str {
        self.part
    }

    fn announce(&self, msg: &str) -> String {
        format!("{} {}", msg, self.part)
    }
}

fn first_sentence(text: &str) -> &str {
    text.split('.').next().unwrap_or(text)
}

fn main() {
    let a = String::from("긴 문자열입니다");
    let result;
    {
        let b = String::from("짧음");
        result = longest(a.as_str(), b.as_str()).to_string();
    }
    println!("{}", result);

    let novel = String::from("Call me Ishmael. Some years ago...");
    let e = Excerpt::new(&novel);
    println!("{} / {}", e.part(), e.announce("주목:"));
    println!("{}", first_word("hello world"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_picks_longer() {
        assert_eq!(longest("abc", "de"), "abc");
        assert_eq!(longest("a", "bc"), "bc");
    }

    #[test]
    fn excerpt_borrows_from_text() {
        let text = String::from("One. Two.");
        let e = Excerpt::new(&text);
        assert_eq!(e.part(), "One");
        assert_eq!(e.announce("->"), "-> One");
    }

    #[test]
    fn first_word_handles_empty() {
        assert_eq!(first_word("  "), "");
        assert_eq!(first_word("hi there"), "hi");
    }
}
```

## 여러 라이프타임과 'static

입력마다 다른 라이프타임을 주어 반환값이 한쪽에만 묶이게 하는 예와 `&'static str`을 반환하는 함수, 제네릭과 라이프타임 바운드를 함께 쓰는 예입니다.

```rust
use std::fmt::Display;

// 반환값은 x에만 묶인다: y는 더 짧게 살아도 된다
fn pick_first<'a, 'b>(x: &'a str, _y: &'b str) -> &'a str {
    x
}

fn status_text(code: u16) -> &'static str {
    match code {
        200 => "OK",
        404 => "Not Found",
        _ => "Unknown",
    }
}

fn announce_longest<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: Display,
{
    println!("공지: {}", ann);
    if x.len() > y.len() { x } else { y }
}

struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Parser { input, pos: 0 }
    }

    // 반환 참조는 Parser가 아니라 입력 문자열에 묶인다
    fn next_token(&mut self) -> Option<&'a str> {
        let rest = &self.input[self.pos..];
        let rest_trim = rest.trim_start();
        if rest_trim.is_empty() {
            return None;
        }
        let start = self.pos + (rest.len() - rest_trim.len());
        let len = rest_trim.find(' ').unwrap_or(rest_trim.len());
        self.pos = start + len;
        Some(&self.input[start..start + len])
    }
}

fn main() {
    let keep;
    {
        let short = String::from("임시");
        keep = pick_first("오래 사는 값", &short);
    }
    println!("{}", keep);
    println!("{}", status_text(404));
    println!("{}", announce_longest("ab", "abc", 1));

    let mut p = Parser::new("let x = 5");
    while let Some(t) = p.next_token() {
        println!("토큰: {}", t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_lifetimes() {
        let keep;
        {
            let tmp = String::from("tmp");
            keep = pick_first("first", &tmp);
        }
        assert_eq!(keep, "first");
    }

    #[test]
    fn static_strings() {
        assert_eq!(status_text(200), "OK");
        assert_eq!(status_text(1), "Unknown");
    }

    #[test]
    fn parser_tokens_outlive_parser() {
        let text = String::from("a  bb ccc");
        let tokens: Vec<&str>;
        {
            let mut p = Parser::new(&text);
            let mut v = Vec::new();
            while let Some(t) = p.next_token() {
                v.push(t);
            }
            tokens = v;
        }
        assert_eq!(tokens, vec!["a", "bb", "ccc"]);
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 lifetimes.rs
.\lifetimes.exe

rustc --edition=2024 --test lifetimes.rs
.\lifetimes.exe
```

## 참고 자료

- [The Rust Book - 라이프타임으로 참조 유효성 검증하기](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Rust By Example - Lifetimes](https://doc.rust-lang.org/rust-by-example/scope/lifetime.html)
- [Rust Reference - Lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html)
- [Rustonomicon - Lifetimes](https://doc.rust-lang.org/nomicon/lifetimes.html)
