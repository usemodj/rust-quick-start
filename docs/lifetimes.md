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

`&'static T`와 `T: 'static`은 다르다. `String`이나 `Vec<i32>`처럼 참조를 전혀 담지 않는 타입도 `T: 'static`을 만족한다(소유한 값이므로 끝까지 살 **수 있다**는 뜻이지, 실제로 끝까지 산다는 뜻은 아니다).

## 라이프타임 바운드와 '_

- **`'b: 'a`**: "`'b`는 `'a`보다 오래 산다"는 바운드이다. `'b`의 참조를 `'a`가 필요한 곳에 줄 수 있다.
- **`T: 'a`**: `T` 안에 든 모든 참조가 `'a`보다 오래 산다. 참조를 담는 제네릭 구조체(`struct Ref<'a, T: 'a>`)에서 나온 표기이며, 요즘은 대부분 자동 추론된다.
- **`'_` (익명 라이프타임)**: 이름을 붙일 필요가 없는 자리에 쓰는 자리표시자이다. `impl Words<'_>`, `fn words_of(t: &str) -> Words<'_>`처럼 "생략된 라이프타임이 여기 있다"는 것을 드러낼 때 쓴다.
- **트레이트 객체**: `Box<dyn Trait>`는 기본적으로 `'static`으로 간주된다. 참조를 담은 값을 넣으려면 `Box<dyn Trait + 'a>`로 적는다.
- **반복자 반환**: `-> impl Iterator<Item = &'a str> + 'a`처럼 입력 참조에 묶는다.

## 빌림이 끝나는 시점(NLL)

참조의 라이프타임은 **스코프 끝이 아니라 마지막으로 사용된 곳까지**이다(Non-Lexical Lifetimes). 그래서 아래 코드는 컴파일된다.

```rust,ignore
let mut s = String::from("a");
let r = &s;
println!("{r}");   // r의 마지막 사용
s.push('b');       // 이 시점에는 r이 이미 끝났으므로 가변 빌림이 가능
```

## 라이프타임 오류를 푸는 방법

| 상황 | 해결 |
| --- | --- |
| 지역 값의 참조를 반환하려 한다 | 소유 타입(`String`, `Vec`)으로 반환 |
| 구조체의 라이프타임 표기가 번거롭다 | 필드를 소유 타입으로 바꾸거나 `clone()` |
| 입력이 여럿인데 한쪽에만 묶인다 | `'a`, `'b`로 분리 |
| 반환값이 입력 구조체가 아니라 원본 데이터에 묶여야 한다 | `Option<&'a str>`처럼 구조체의 `'a`를 반환 |
| 트레이트 객체가 참조를 담는다 | `Box<dyn Trait + 'a>` |
| 정말 어떤 수명도 맞지 않는다 | 설계를 바꿔 `Rc`/`Arc`로 공유 소유 |

## 흔한 실수

- 지역 변수에 대한 참조를 반환한다. 소유 타입(`String`)으로 반환하세요.
- 라이프타임 표기가 수명을 연장해 줄 것이라고 기대한다. 표기는 검사 규칙을 설명할 뿐입니다.
- 서로 무관한 참조에 같은 `'a`를 붙여 과도하게 제한한다. 필요하면 `'a`, `'b`로 분리하세요.
- `impl<'a> Excerpt<'a>`에서 `<'a>`를 빠뜨린다.
- 구조체 메서드가 반환하는 참조가 `&self`에 묶여(규칙 3) 구조체보다 오래 쓸 수 없게 된다. 원본 데이터에 묶고 싶으면 `-> &'a str`처럼 구조체의 라이프타임을 명시한다.
- 컴파일러가 시킨다고 `'static`을 붙여 문제를 덮는다. 근본 원인(참조 대신 소유가 필요한지)을 먼저 확인한다.
- 같은 데이터를 가리키는 `&mut`와 `&`를 동시에 살려 두면 라이프타임과 무관하게 빌림 규칙 위반이다.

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

### Parser의 반환 참조가 묶이는 대상

`next_token`의 주석 "반환 참조는 Parser가 아니라 입력 문자열에 묶인다"를 4단계로 풀어 설명합니다. 핵심은 `next_token`의 반환 타입이 `Option<&'a str>`라는 점입니다. `'a`는 `Parser<'a>`가 입력 `&'a str`을 빌릴 때 쓴 수명이고, `Parser` 값 자체나 `&mut self` 호출의 수명이 아닙니다.

#### 1. 수명이 어디서 왔나

```rust,ignore
struct Parser<'a> { input: &'a str, pos: usize }
```

`input`은 `&'a str`입니다. `Parser`가 가진 것은 원본 문자열을 가리키는 참조(포인터)이고, 문자열 데이터는 `Parser` 밖에 있습니다. 데이터가 사는 기간이 `'a`입니다.

#### 2. 어떻게 반환 참조가 `'a`가 되나

`self.input`은 `&'a str`입니다. 공유 참조는 `Copy`이므로, `&self.input[start..start + len]`는 `&mut self`를 거치지 않고 **원본 문자열을 직접 다시 빌리는** 것으로 취급됩니다. 그래서 결과의 수명을 `'a`까지 늘릴 수 있습니다. 이 수명이 `&mut self`의 짧은 수명에 묶이지 않는다는 뜻입니다.

#### 3. 수명을 생략하면 달라지는 점

```rust,ignore
fn next_token(&mut self) -> Option<&str>   // 생략 규칙: &mut self의 수명이 붙음
```

생략 규칙은 `&self`/`&mut self`가 있으면 반환 참조에 그 수명을 붙입니다. 이 경우 반환값이 `Parser`를 **가변으로 빌린 상태**에 묶입니다.

```rust,ignore
let mut p = Parser::new("a b c");
let t1 = p.next_token();   // &mut p 빌림이 t1이 살아 있는 동안 유지됨
let t2 = p.next_token();   // 오류 E0499: p를 두 번 가변으로 빌림
println!("{t1:?} {t2:?}");
```

`Option<&'a str>`이면 `t1`이 `p`를 빌리고 있지 않으므로 위 코드가 통과합니다. 토큰을 여러 개 모아 두는 파서에서 꼭 필요한 성질입니다.

| 반환 타입 | 묶이는 대상 | 토큰 2개를 동시에 보관 | `Parser`가 먼저 사라진 뒤 토큰 사용 |
| --- | --- | --- | --- |
| `Option<&'a str>` | 입력 문자열 | 가능 | 가능 |
| `Option<&str>` (생략) | `&mut self` | E0499 | 불가능 |

#### 4. 한 가지 더: 파서가 먼저 사라져도 괜찮다

```rust,ignore
let text = String::from("a b c");
let first = {
    let mut p = Parser::new(&text);
    p.next_token()          // 반환값은 text에 묶임
};                          // p는 여기서 drop
println!("{first:?}");      // 정상: text가 살아 있으면 유효
```

반대로 입력 문자열 `text`가 먼저 사라지면 컴파일 오류입니다(E0597, `text does not live long enough`). 반환 참조가 묶인 대상은 `Parser`가 아니라 `text`이기 때문입니다.

```rust,ignore
let first;
{
    let text = String::from("a b c");
    let mut p = Parser::new(&text);
    first = p.next_token();
}                          // text가 여기서 사라짐
println!("{first:?}");     // E0597: 반환 참조의 원본이 이미 사라졌다
```

위의 `parser_tokens_outlive_parser` 테스트가 "파서는 사라지고 입력은 남는" 경우를 확인합니다.

## 라이프타임 바운드와 반복자 예제

`'b: 'a` 바운드, `'_`, 반복자 반환, 참조를 담는 `Iterator` 구조체, 라이프타임이 둘인 구조체, `Box<dyn Trait + 'a>`, 소유 타입으로 푸는 방법을 한 파일에서 다룬다.

```rust
use std::collections::HashMap;
use std::fmt::Debug;

// 1. 라이프타임 바운드 'b: 'a ('b는 'a보다 오래 산다)
fn pick<'a, 'b: 'a>(x: &'a str, y: &'b str, first: bool) -> &'a str {
    if first { x } else { y }
}

// 2. 익명 라이프타임 '_ : 생략된 라이프타임을 명시적으로 드러낸다
struct Words<'a> {
    text: &'a str,
}

impl Words<'_> {
    fn count(&self) -> usize {
        self.text.split_whitespace().count()
    }
}

fn words_of(text: &str) -> Words<'_> {
    Words { text }
}

// 3. 반복자를 반환할 때 입력 참조의 라이프타임에 묶는다
fn long_words<'a>(text: &'a str, min: usize) -> impl Iterator<Item = &'a str> + 'a {
    text.split_whitespace().filter(move |w| w.chars().count() >= min)
}

// 4. 참조를 보관하는 구조체 + Iterator 구현
struct Windows2<'a, T> {
    data: &'a [T],
    pos: usize,
}

impl<'a, T> Iterator for Windows2<'a, T> {
    type Item = (&'a T, &'a T);
    fn next(&mut self) -> Option<Self::Item> {
        let pair = (self.data.get(self.pos)?, self.data.get(self.pos + 1)?);
        self.pos += 1;
        Some(pair)
    }
}

// 5. 서로 다른 출처의 참조를 담는 구조체
struct Diff<'old, 'new> {
    old: &'old str,
    new: &'new str,
}

impl<'old, 'new> Diff<'old, 'new> {
    fn changed(&self) -> bool {
        self.old != self.new
    }
    // 반환 참조는 Diff가 아니라 원본 문자열('new)에 묶인다
    fn new_text(&self) -> &'new str {
        self.new
    }
}

// 6. 트레이트 객체의 라이프타임: Box<dyn Trait + 'a>
trait Greeter {
    fn greet(&self) -> String;
}

struct Named<'a>(&'a str);

impl Greeter for Named<'_> {
    fn greet(&self) -> String {
        format!("안녕, {}", self.0)
    }
}

fn boxed<'a>(name: &'a str) -> Box<dyn Greeter + 'a> {
    Box::new(Named(name))
}

// 7. 참조 대신 소유 타입으로 해결: 라이프타임이 필요 없다
fn longest_owned(x: &str, y: &str) -> String {
    (if x.len() >= y.len() { x } else { y }).to_string()
}

// 8. 맵에서 참조를 꺼내 반환: 맵의 라이프타임에 묶인다
fn lookup<'m>(m: &'m HashMap<String, String>, key: &str) -> Option<&'m str> {
    m.get(key).map(String::as_str)
}

// 9. T: 'static 바운드: 참조를 담지 않는 값(소유한 값)도 만족한다
fn print_static<T: Debug + 'static>(v: T) -> String {
    format!("{v:?}")
}

fn main() {
    let a = String::from("긴 문장");
    println!("{}", pick(&a, "x", false));

    let w = words_of("a bb ccc");
    println!("{}", w.count());
    println!("{:?}", long_words("a bb ccc dddd", 3).collect::<Vec<_>>());

    let v = [1, 2, 3, 4];
    println!("{:?}", Windows2 { data: &v, pos: 0 }.collect::<Vec<_>>());

    let old = String::from("old");
    let kept;
    {
        let new = String::from("new");
        let d = Diff { old: &old, new: &new };
        println!("{}", d.changed());
        kept = d.new_text().len();
    }
    println!("{kept}");

    let name = String::from("철수");
    println!("{}", boxed(&name).greet());
    println!("{}", longest_owned("ab", "abc"));

    let m = HashMap::from([("k".to_string(), "v".to_string())]);
    println!("{:?} {:?}", lookup(&m, "k"), lookup(&m, "z"));
    println!("{}", print_static(vec![1, 2]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_and_elision() {
        assert_eq!(pick("a", "b", true), "a");
        assert_eq!(words_of("a b c").count(), 3);
    }

    #[test]
    fn iterator_borrows_input() {
        let text = String::from("a bb ccc dddd");
        let v: Vec<&str> = long_words(&text, 3).collect();
        assert_eq!(v, vec!["ccc", "dddd"]);
    }

    #[test]
    fn struct_iterator_yields_pairs() {
        let d = [1, 2, 3];
        let pairs: Vec<_> = Windows2 { data: &d, pos: 0 }.collect();
        assert_eq!(pairs, vec![(&1, &2), (&2, &3)]);
        assert_eq!(Windows2 { data: &[0u8; 1], pos: 0 }.count(), 0);
    }

    #[test]
    fn independent_lifetimes_in_struct() {
        let old = String::from("a");
        let n;
        {
            let new = String::from("b");
            let d = Diff { old: &old, new: &new };
            assert!(d.changed());
            n = d.new_text().to_string();
        }
        assert_eq!(n, "b");
    }

    #[test]
    fn boxed_trait_object_with_lifetime() {
        let name = String::from("영희");
        assert_eq!(boxed(&name).greet(), "안녕, 영희");
    }

    #[test]
    fn owned_and_map_lookup() {
        assert_eq!(longest_owned("a", "bb"), "bb");
        let m = HashMap::from([("k".to_string(), "v".to_string())]);
        assert_eq!(lookup(&m, "k"), Some("v"));
        assert_eq!(lookup(&m, "z"), None);
        assert_eq!(print_static("x"), "\"x\"");
    }
}
```

```text
x
3
["ccc", "dddd"]
[(1, 2), (2, 3), (3, 4)]
true
3
안녕, 철수
abc
Some("v") None
[1, 2]
```

## 제네릭·트레이트 바운드·라이프타임 함께 쓰기 예제

세 가지는 모두 `<...>` 안에 선언합니다. **라이프타임 매개변수를 먼저**, 그다음 타입 매개변수를 씁니다(`<'a, T>`). 바운드는 `T: Display`처럼 인라인으로 쓰거나 `where` 절에 씁니다.

| 요소 | 예 | 역할 |
| --- | --- | --- |
| 라이프타임 매개변수 | `'a` | 반환·필드 참조가 어느 입력과 같은 수명인지 |
| 제네릭 타입 매개변수 | `T` | 여러 타입에서 같은 코드를 재사용 |
| 트레이트 바운드 | `T: Display`, `T: PartialOrd + Display` | `T`에 요구하는 능력 |

```rust
use std::fmt::Display;

// 'a: 라이프타임, T: 제네릭 타입 매개변수, Display: 트레이트 바운드
fn longest_with_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: Display,
{
    println!("공지: {ann}");
    if x.len() >= y.len() { x } else { y }
}

// 구조체에 세 가지가 모두 들어간 경우
struct Largest<'a, T>
where
    T: PartialOrd + Display,
{
    items: &'a [T],
}

impl<'a, T> Largest<'a, T>
where
    T: PartialOrd + Display,
{
    fn new(items: &'a [T]) -> Self {
        Largest { items }
    }

    // 반환 참조는 구조체가 빌린 슬라이스(&'a)와 같은 수명
    fn max(&self) -> Option<&'a T> {
        let mut iter = self.items.iter();
        let mut best = iter.next()?;
        for item in iter {
            if item > best {
                best = item;
            }
        }
        Some(best)
    }

    fn describe(&self) -> String {
        match self.max() {
            Some(m) => format!("최댓값 {m} (총 {}개)", self.items.len()),
            None => "비어 있음".to_string(),
        }
    }
}

fn main() {
    let a = String::from("rustacean");
    let result;
    {
        let b = "ferris";
        result = longest_with_announcement(a.as_str(), b, 2024);
    }
    println!("더 긴 문자열: {result}");

    let nums = [3, 9, 4];
    let words = ["pear", "apple", "zebra"];
    println!("{}", Largest::new(&nums).describe());
    println!("{}", Largest::new(&words).describe());
    let empty: [f64; 0] = [];
    println!("{}", Largest::new(&empty).describe());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_accepts_any_display_announcement() {
        assert_eq!(longest_with_announcement("ab", "abc", 1), "abc");
        assert_eq!(longest_with_announcement("abcd", "abc", "공지"), "abcd");
        assert_eq!(longest_with_announcement("a", "b", 1.5), "a");
    }

    #[test]
    fn largest_works_for_several_types() {
        assert_eq!(Largest::new(&[3, 9, 4]).max(), Some(&9));
        assert_eq!(Largest::new(&["pear", "zebra"]).max(), Some(&"zebra"));
        assert_eq!(Largest::new(&[1.5, 0.5]).max(), Some(&1.5));
    }

    #[test]
    fn empty_slice_has_no_max() {
        let empty: [i32; 0] = [];
        assert_eq!(Largest::new(&empty).max(), None);
        assert_eq!(Largest::new(&empty).describe(), "비어 있음");
    }

    #[test]
    fn result_outlives_the_struct() {
        let data = vec![5, 8, 2];
        let best = {
            let l = Largest::new(&data);
            l.max()
        }; // l은 사라졌지만 반환 참조는 data를 빌린 것이라 유효
        assert_eq!(best, Some(&8));
    }
}
```

```text
공지: 2024
더 긴 문자열: rustacean
최댓값 9 (총 3개)
최댓값 zebra (총 3개)
비어 있음
```

읽는 포인트는 다음과 같습니다.

- `longest_with_announcement`에서 `ann: T`는 참조가 아니므로 `'a`와 무관합니다. 반환값의 수명은 `x`, `y`에만 묶입니다. `T`는 `Display`만 구현하면 정수, 문자열, 실수 무엇이든 됩니다.
- `Largest<'a, T>`는 슬라이스를 **빌리므로** `'a`가 필요하고, 값을 비교·출력하므로 `T: PartialOrd + Display` 바운드가 필요합니다. 바운드가 길어지면 이 예제처럼 `where` 절로 빼서 선언부를 `<'a, T>`로 짧게 유지하면 읽기 쉽습니다(`struct Largest<'a, T: PartialOrd + Display>`처럼 인라인으로 써도 같은 뜻입니다). `impl` 블록에서도 같은 선언과 바운드를 반복해야 합니다.
- `max`가 `Option<&'a T>`를 반환하는 점이 핵심입니다. `&self`의 수명이 아니라 `'a`를 쓰므로 `Largest` 값이 사라진 뒤에도 결과 참조를 쓸 수 있습니다(`result_outlives_the_struct` 테스트). 반환 타입을 `Option<&T>`로 쓰면 생략 규칙이 `&self`의 수명을 붙여 이 테스트가 `` `l` does not live long enough``(E0597)로 컴파일되지 않습니다.
- `T`에 `PartialOrd`나 `Display`가 없는 타입(예: 아무 트레이트도 구현하지 않은 `struct P;`)을 넣으면 `Largest::new`에서 트레이트 바운드 오류(E0277)가 납니다.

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
