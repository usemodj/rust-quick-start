# 패턴과 매칭 심화

[14장 열거형과 패턴 매칭](/docs/enums)에서 `match`, `if let`의 기본을 다뤘습니다. 이 장은 패턴이 쓰이는 모든 자리와 패턴 문법을 한 곳에 정리합니다.

1. 패턴이 쓰이는 곳
2. 반박 가능성: 실패할 수 있는 패턴과 없는 패턴
3. 패턴 문법 총정리
4. 구조 분해: 구조체, 튜플, 열거형, 중첩
5. 참조와 바인딩 모드: `ref`, `&`, `box`가 없는 이유
6. 가드, `@` 바인딩, 범위
7. 슬라이스 패턴
8. `let else`, `if let` 체인, `matches!`
9. 완전성 검사와 `#[non_exhaustive]`
10. 실전 예제: 간단한 명령 해석기
11. 흔한 컴파일 에러

## 패턴이 쓰이는 곳

패턴은 `match`에만 있지 않습니다. 다음 자리에서 모두 패턴 문법을 씁니다.

```rust
fn print_point(&(x, y): &(i32, i32)) {       // 함수 매개변수
    println!("({x}, {y})");
}

fn main() {
    let (a, b) = (1, 2);                      // let 문
    println!("{a} {b}");

    let pairs = vec![(1, 'a'), (2, 'b')];
    for (n, c) in &pairs {                    // for 루프
        println!("{n}{c}");
    }

    let closure = |(x, y): (i32, i32)| x + y; // 클로저 매개변수
    println!("{}", closure((3, 4)));

    if let Some(v) = pairs.first() {          // if let
        println!("{v:?}");
    }

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {       // while let
        println!("{top}");
    }

    print_point(&(5, 6));
}
```

| 위치 | 예 | 실패 가능 |
| --- | --- | --- |
| `let` | `let (a, b) = t;` | 불가(반드시 일치해야 함) |
| 함수·클로저 매개변수 | `fn f(&(x, y): &(i32, i32))` | 불가 |
| `for` | `for (i, v) in it.enumerate()` | 불가 |
| `match` | `Some(x) => ...` | 가능(여러 갈래 중 선택) |
| `if let`, `while let`, `let else` | `if let Ok(n) = r` | 가능 |

## 반박 가능성

패턴은 어떤 값이든 반드시 일치하면 **반박 불가능(irrefutable)**, 일치하지 않을 수 있으면 **반박 가능(refutable)** 입니다. `let`, `for`, 함수 매개변수에는 반박 불가능한 패턴만 쓸 수 있습니다.

```rust,ignore
fn main() {
    let opt: Option<i32> = Some(3);
    let Some(x) = opt;   // 컴파일 에러
    println!("{x}");
}
```

```text
error[E0005]: refutable pattern in local binding
  |     let Some(x) = opt;
  |         ^^^^^^^ pattern `None` not covered
help: you might want to use `let else` to handle the variant that isn't matched
```

`None`일 때의 처리가 없기 때문입니다. `if let`, `match`, `let else` 중 하나로 고칩니다. 반대로 `if let x = 5 { }`처럼 항상 일치하는 패턴을 `if let`에 쓰면 "irrefutable `if let` pattern" 경고가 나옵니다.

## 패턴 문법 총정리

| 문법 | 의미 | 예 |
| --- | --- | --- |
| 리터럴 | 값이 같을 때 | `1`, `'a'`, `"hi"`, `true` |
| 변수 | 무엇이든 일치하고 이름에 바인딩 | `x` |
| `_` | 무엇이든 일치, 바인딩하지 않음 | `_` |
| `_name` | 바인딩하지만 미사용 경고를 끔 | `_unused` |
| `..` | 나머지 필드·원소 생략 | `Point { x, .. }` |
| `\|` | 여러 패턴 중 하나 | `1 \| 2` |
| `a..=b` | 닫힌 범위(정수, `char`) | `'a'..='z'` |
| `a..`, `..=b` | 반열린 범위 | `100..`, `..=0` |
| `x @ 패턴` | 검사하면서 값을 바인딩 | `n @ 1..=9` |
| `(a, b)` | 튜플 | `(0, y)` |
| `S { f, g: p }` | 구조체 | `Point { x: 0, y }` |
| `E::V(p)` | 열거형 | `Some(n)` |
| `[a, .., z]` | 슬라이스·배열 | `[first, rest @ ..]` |
| `&p`, `&mut p` | 참조를 벗겨 매칭 | `&(a, b)` |
| `ref`, `ref mut` | 참조로 바인딩 | `ref name` |
| 상수·경로 | 상수나 연관 상수와 비교 | `MAX`, `i32::MAX` |

리터럴과 상수는 값이 같은지 비교하지만, 소문자 식별자는 **새 변수**입니다. 이 차이가 아래 함정의 원인입니다.

```rust
fn main() {
    let target = 5;
    let n = 7;
    match n {
        target => println!("항상 여기로 옴: {target}"), // 새 변수 target이 n을 가림
    }
}
```

변수와 비교하려면 가드(`x if x == target`)를 쓰거나 `const`로 선언합니다. 컴파일러는 뒤의 갈래가 도달 불가능하다고 경고해 줍니다.

## 구조 분해

### 구조체와 튜플

```rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 0, y: 7 };

    let Point { x, y } = p;            // 필드 이름 그대로 바인딩
    println!("{x} {y}");

    let Point { x: px, y: py } = p;    // 다른 이름으로 바인딩
    println!("{px} {py}");

    match p {
        Point { x: 0, y } => println!("y축 위, y={y}"),
        Point { x, y: 0 } => println!("x축 위, x={x}"),
        Point { .. } => println!("그 외"),
    }
}
```

필드 일부만 쓰려면 `..`을 씁니다. 튜플은 `(first, .., last)`처럼 가운데를 생략할 수 있습니다(`..`은 한 패턴에 한 번만).

### 열거형과 중첩

```rust
enum Color {
    Rgb(u8, u8, u8),
    Hsv(u16, u8, u8),
}

enum Shape {
    Circle { center: (i32, i32), radius: u32 },
    Rect { top_left: (i32, i32), size: (u32, u32) },
    Colored(Box<Shape>, Color),
}

fn describe(s: &Shape) -> String {
    match s {
        Shape::Circle { center: (0, 0), radius } => format!("원점 중심, 반지름 {radius}"),
        Shape::Circle { radius, .. } => format!("반지름 {radius}"),
        Shape::Rect { size: (w, h), .. } if w == h => format!("정사각형 {w}"),
        Shape::Rect { size: (w, h), .. } => format!("{w}x{h} 직사각형"),
        Shape::Colored(inner, Color::Rgb(255, 0, 0)) => format!("빨강 {}", describe(inner)),
        Shape::Colored(inner, _) => format!("색칠된 {}", describe(inner)),
    }
}

fn main() {
    let s = Shape::Colored(
        Box::new(Shape::Rect { top_left: (0, 0), size: (3, 3) }),
        Color::Rgb(255, 0, 0),
    );
    println!("{}", describe(&s));
    println!("{}", describe(&Shape::Circle { center: (0, 0), radius: 2 }));
    let _ = Color::Hsv(0, 0, 0);
}
```

`Box` 안쪽은 패턴으로 직접 들여다볼 수 없으므로 `inner`로 바인딩한 뒤 함수로 다시 처리했습니다.

## 참조와 바인딩 모드

참조를 매칭하면 **기본 바인딩 모드(default binding modes)** 덕분에 대부분 `&`나 `ref`를 쓸 필요가 없습니다. 참조 값을 구조적으로 매칭하면 안쪽 바인딩도 자동으로 참조가 됩니다.

```rust
fn main() {
    let pair: &(String, i32) = &("rust".to_string(), 2024);

    let (name, year) = pair;       // name: &String, year: &i32
    println!("{name} {year}");

    let mut opt = Some(String::from("hi"));
    if let Some(s) = &mut opt {    // s: &mut String
        s.push('!');
    }
    println!("{opt:?}");
}
```

소유권도 주의해야 합니다. 값을 직접 매칭하면 일부 필드가 **이동**되어 원본을 쓸 수 없게 됩니다.

```rust,ignore
fn main() {
    let opt = Some(String::from("hello"));

    if let Some(s) = opt {
        println!("{s}");
    }
    println!("{opt:?}");   // 컴파일 에러
}
```

```text
error[E0382]: borrow of partially moved value: `opt`
  |     if let Some(s) = opt {
  |                 - value partially moved here
```

`if let Some(s) = &opt`로 참조를 매칭하거나, `opt.as_ref()`, `opt.as_deref()`를 사용해 고칩니다. 구버전 코드에 보이는 `ref`/`ref mut` 키워드는 같은 목적(이동 대신 참조로 바인딩)이며, 지금은 거의 필요하지 않습니다. `&`는 반대로 참조를 벗기는 패턴입니다.

```rust
fn main() {
    let v = vec![(1, 2), (3, 4)];
    let sum: i32 = v.iter().map(|&(a, b)| a + b).sum(); // &를 패턴으로 벗김
    println!("{sum}");
}
```

## 가드, @ 바인딩, 범위

```rust
fn classify(n: i32) -> String {
    match n {
        i32::MIN..=-1 => "음수".to_string(),
        0 => "영".to_string(),
        small @ 1..=9 => format!("한 자리 {small}"),
        big @ (10..=99 | 1000..) => format!("특별한 큰 수 {big}"),
        x if x % 2 == 0 => format!("짝수 {x}"),
        x => format!("홀수 {x}"),
    }
}

fn main() {
    for n in [-5, 0, 7, 42, 500, 1001, 501] {
        println!("{n} -> {}", classify(n));
    }
}
```

- 가드(`if`)는 패턴이 일치한 뒤에 평가되는 추가 조건입니다. 가드가 있는 갈래는 컴파일러가 완전성 계산에서 **제외**하므로 마지막에 가드 없는 갈래가 필요합니다.
- `|`와 가드를 같이 쓰면 가드는 **모든 대안**에 적용됩니다. `1 | 2 if cond`는 `(1 | 2) if cond`입니다.
- `@` 뒤에는 패턴을 쓰며, 여러 대안은 괄호로 감쌉니다(`big @ (10..=99 | 1000..)`).
- 범위 패턴은 정수와 `char`만 가능하며(실수 불가), `..=`는 닫힌 범위, `a..`는 하한만 있는 범위입니다.

## 슬라이스 패턴

배열과 슬라이스는 길이와 모양으로 매칭할 수 있습니다.

```rust
fn describe(v: &[i32]) -> String {
    match v {
        [] => "비어 있음".to_string(),
        [x] => format!("원소 하나: {x}"),
        [first, .., last] if first == last => format!("처음과 끝이 같음: {first}"),
        [first, rest @ ..] => format!("처음 {first}, 나머지 {}개", rest.len()),
    }
}

fn sum(v: &[i32]) -> i32 {
    match v {
        [] => 0,
        [head, tail @ ..] => head + sum(tail),
    }
}

fn main() {
    println!("{}", describe(&[]));
    println!("{}", describe(&[5]));
    println!("{}", describe(&[1, 2, 1]));
    println!("{}", describe(&[1, 2, 3]));
    println!("{}", sum(&[1, 2, 3, 4]));

    let [a, b, c] = [10, 20, 30]; // 배열은 길이가 고정이라 let에서도 반박 불가능
    println!("{a} {b} {c}");
}
```

`rest @ ..`로 나머지를 슬라이스로 받습니다. 길이를 알 수 없는 슬라이스에서는 `[a, b]` 같은 고정 길이 패턴이 실패할 수 있으므로 반박 가능한 패턴입니다. 문자열(`&str`)은 슬라이스 패턴을 쓸 수 없고, `match s { "go" => ..., _ => ... }`처럼 리터럴과만 비교합니다.

## let else, if let 체인, matches!

### let else

일치하지 않으면 **반드시 빠져나가야** 하는(`return`, `break`, `continue`, `panic!`) 조기 반환용 문법입니다. 성공하면 바인딩이 바깥 스코프에 남아 중첩이 줄어듭니다.

```rust
fn parse_pair(input: &str) -> Option<(i32, i32)> {
    let Some((a, b)) = input.split_once(',') else {
        return None;
    };
    let Ok(a) = a.trim().parse::<i32>() else {
        return None;
    };
    let Ok(b) = b.trim().parse::<i32>() else {
        return None;
    };
    Some((a, b))
}

fn main() {
    println!("{:?}", parse_pair("3, 4"));
    println!("{:?}", parse_pair("x, 4"));
    println!("{:?}", parse_pair("34"));
}
```

`else` 블록이 빠져나가지 않고 끝나면 컴파일 에러입니다(`else` clause of `let...else` does not diverge).

### if let 체인

Rust 2024 에디션(1.88 이상)에서는 `&&`로 `let` 조건과 일반 조건을 한 줄에 잇는 **let 체인**을 쓸 수 있습니다. 이전 에디션에서는 중첩 `if let`이나 `match`에 가드를 사용합니다.

```rust
fn main() {
    let input = Some("42");
    if let Some(s) = input
        && let Ok(n) = s.parse::<i32>()
        && n > 10
    {
        println!("큰 수: {n}");
    }
}
```

### matches!

불리언만 필요할 때 씁니다. 가드도 쓸 수 있습니다.

```rust
fn main() {
    let c = 'k';
    println!("{}", matches!(c, 'a'..='z' | 'A'..='Z'));

    let n = Some(8);
    println!("{}", matches!(n, Some(x) if x > 5));

    let words = ["go", "stop", "go"];
    println!("{}", words.iter().filter(|w| matches!(**w, "go")).count());
}
```

## 완전성 검사와 non_exhaustive

`match`는 모든 경우를 다루지 않으면 컴파일되지 않습니다. 열거형에 변형을 추가하면 모든 `match`에서 에러가 나므로 **빠뜨린 처리를 컴파일러가 찾아 줍니다.**

```rust,ignore
enum Command {
    Start,
    Stop,
    Pause,
}

fn run(c: Command) -> &'static str {
    match c {
        Command::Start => "시작",
        Command::Stop => "정지",
    }
}
```

```text
error[E0004]: non-exhaustive patterns: `Command::Pause` not covered
```

`_`로 나머지를 한 번에 받으면 편하지만 나중에 변형이 늘어도 컴파일러가 알려 주지 못합니다. 변형이 자주 바뀌는 내부 열거형에서는 `_` 대신 변형을 모두 나열하는 편이 안전합니다.

라이브러리가 `#[non_exhaustive]`를 붙인 열거형은 다른 크레이트에서 매칭할 때 반드시 `_` 갈래가 필요합니다. 변형을 추가해도 하위 호환이 깨지지 않게 하려는 장치입니다. 같은 속성을 구조체에 붙이면 다른 크레이트에서 구조체 리터럴로 만들거나 `..` 없이 구조 분해할 수 없습니다.

정수 범위도 완전성이 검사됩니다. `u8`의 `0..=255`를 모두 덮으면 `_`가 필요 없습니다.

```rust
fn bucket(n: u8) -> &'static str {
    match n {
        0..=99 => "낮음",
        100..=199 => "중간",
        200..=255 => "높음",
    }
}

fn main() {
    println!("{} {} {}", bucket(5), bucket(150), bucket(250));
}
```

## 실전 예제: 간단한 명령 해석기

슬라이스 패턴, 구조 분해, 가드, `let else`를 합친 예제입니다.

```rust
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum Command {
    Set { key: String, value: i64 },
    Get(String),
    Incr(String, i64),
    Del(String),
    Quit,
}

fn parse(line: &str) -> Result<Command, String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts.as_slice() {
        ["set", key, value] => {
            let Ok(value) = value.parse() else {
                return Err(format!("숫자가 아님: {value}"));
            };
            Ok(Command::Set { key: key.to_string(), value })
        }
        ["get", key] => Ok(Command::Get(key.to_string())),
        ["incr", key] => Ok(Command::Incr(key.to_string(), 1)),
        ["incr", key, by] => by
            .parse()
            .map(|by| Command::Incr(key.to_string(), by))
            .map_err(|_| format!("숫자가 아님: {by}")),
        ["del", key] => Ok(Command::Del(key.to_string())),
        ["quit" | "exit"] => Ok(Command::Quit),
        [] => Err("빈 입력".to_string()),
        [other, ..] => Err(format!("알 수 없는 명령: {other}")),
    }
}

fn execute(store: &mut HashMap<String, i64>, cmd: Command) -> Option<String> {
    match cmd {
        Command::Set { key, value } => {
            store.insert(key, value);
            Some("OK".to_string())
        }
        Command::Get(key) => Some(match store.get(&key) {
            Some(v) => v.to_string(),
            None => "(없음)".to_string(),
        }),
        Command::Incr(key, by) => {
            let v = store.entry(key).or_insert(0);
            *v += by;
            Some(v.to_string())
        }
        Command::Del(key) => Some(if store.remove(&key).is_some() { "삭제됨" } else { "(없음)" }.to_string()),
        Command::Quit => None,
    }
}

fn main() {
    let mut store = HashMap::new();
    let script = ["set a 10", "incr a", "incr a 5", "get a", "get b", "set x y", "foo", "del a", "quit"];
    for line in script {
        match parse(line) {
            Ok(cmd) => match execute(&mut store, cmd) {
                Some(out) => println!("{line} => {out}"),
                None => break,
            },
            Err(e) => println!("{line} => 오류: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_commands() {
        assert_eq!(parse("get k"), Ok(Command::Get("k".into())));
        assert_eq!(parse("exit"), Ok(Command::Quit));
        assert!(parse("").is_err());
        assert!(parse("set a b").is_err());
    }

    #[test]
    fn executes_commands() {
        let mut store = HashMap::new();
        execute(&mut store, Command::Set { key: "a".into(), value: 1 });
        assert_eq!(execute(&mut store, Command::Incr("a".into(), 2)), Some("3".to_string()));
    }
}
```

`parts.as_slice()`로 `Vec`을 슬라이스로 바꿔야 `["set", key, value]` 같은 패턴을 쓸 수 있습니다. 문자열 리터럴과 변수 바인딩을 한 패턴에 섞을 수 있다는 점이 핵심입니다.

## 흔한 컴파일 에러

| 에러 | 원인 | 해결 |
| --- | --- | --- |
| E0004 non-exhaustive patterns | 일부 경우 누락 | 갈래 추가 또는 `_` |
| E0005 refutable pattern in local binding | `let`에 실패 가능한 패턴 | `let else`, `if let`, `match` |
| E0382 partially moved value | 매칭하며 필드가 이동됨 | `&`로 참조 매칭, `as_ref()`, `clone()` |
| E0408 variable not bound in all patterns | `\|`의 각 대안이 같은 변수를 바인딩하지 않음 | 모든 대안에 같은 이름·타입으로 바인딩 |
| E0308 mismatched types | 갈래마다 반환 타입이 다름 | 갈래 값을 같은 타입으로 맞춤 |
| unreachable pattern (경고) | 앞의 갈래가 이미 모두 덮음 | 순서 조정, 소문자 이름이 새 변수인지 확인 |

팁:

- 갈래는 **위에서 아래로** 평가되므로 구체적인 패턴을 먼저, 포괄적인 패턴(`_`, 변수)을 나중에 둡니다.
- 바인딩이 필요 없는 큰 필드는 `..`로 생략해 코드를 짧게 유지합니다.
- 한 갈래가 길어지면 함수로 분리하고, 같은 `match`가 여러 곳에 반복되면 열거형의 메서드로 옮깁니다.

## 참고 자료

- [The Rust Book: Patterns and Matching](https://doc.rust-lang.org/book/ch19-00-patterns.html)
- [Rust Reference: Patterns](https://doc.rust-lang.org/reference/patterns.html)
- [Rust by Example: Pattern matching](https://doc.rust-lang.org/rust-by-example/flow_control/match.html)
