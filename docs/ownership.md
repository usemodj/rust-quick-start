# 소유권(Ownership)

소유권은 Rust가 가비지 컬렉터 없이 메모리 안전성을 보장하는 핵심 규칙입니다. 모든 값에는 정확히 하나의 소유자(owner)가 있고, 소유자가 스코프를 벗어나면 값은 자동으로 정리됩니다. 이 장에서는 소유권 규칙, 이동(move), 복제(clone), `Copy` 타입, 함수와 소유권의 관계를 살펴봅니다.

## 소유권의 세 가지 규칙

- Rust의 모든 값은 소유자라고 불리는 변수를 가진다.
- 한 시점에 소유자는 하나뿐이다.
- 소유자가 스코프를 벗어나면 값은 버려진다(`drop`).

이 규칙 덕분에 이중 해제(double free), 해제 후 사용(use-after-free), 메모리 누수 대부분이 컴파일 시점에 차단됩니다. 규칙을 어기면 런타임 오류가 아니라 **컴파일 오류**가 납니다.

## 스택과 힙

| 구분 | 스택 | 힙 |
| --- | --- | --- |
| 크기 | 컴파일 시점에 고정 | 런타임에 결정 |
| 속도 | 매우 빠름 | 할당기를 거치므로 상대적으로 느림 |
| 예시 | `i32`, `bool`, `char`, 튜플(고정 크기 요소) | `String`, `Vec<T>`, `Box<T>` |
| 정리 | 스코프 종료 시 pop | 소유자의 `Drop`이 해제 |

`String`은 스택에 (포인터, 길이, 용량) 세 값을 두고 실제 문자열 데이터는 힙에 둡니다. 소유권 규칙은 이 힙 데이터를 누가 해제할지 명확히 정하기 위해 존재합니다.

## 이동(move)

힙을 가진 값을 다른 변수에 대입하면 소유권이 **이동**합니다. 이전 변수는 더 이상 사용할 수 없습니다.

```rust,ignore
fn main() {
    let a = String::from("hello");
    let b = a; // 소유권이 b로 이동
    println!("{a}"); // 컴파일 오류: borrow of moved value: `a`
    println!("{b}");
}
```

만약 `a`와 `b`가 같은 힙 메모리를 가리킨 채 둘 다 해제를 시도하면 이중 해제가 발생합니다. Rust는 얕은 복사 후 이전 변수를 무효화하는 방식(이동)으로 이를 막습니다.

## 복제(clone)와 Copy

깊은 복사가 필요하면 `clone`을 명시적으로 호출합니다. 비용이 드는 작업이므로 코드에서 눈에 띄도록 일부러 명시하게 되어 있습니다.

정수, 부동소수점, `bool`, `char`처럼 스택에만 있는 단순한 타입은 `Copy` 트레이트를 구현하므로 대입해도 이동하지 않고 비트 단위로 복사됩니다. `Copy`는 `Drop`을 구현한 타입에는 붙일 수 없습니다.

| 타입 | `Copy` 여부 |
| --- | --- |
| `i32`, `u64`, `f64`, `bool`, `char` | 예 |
| `&T` (공유 참조) | 예 |
| `(i32, i32)` | 예 (모든 요소가 `Copy`일 때) |
| `String`, `Vec<T>`, `Box<T>` | 아니오 |
| `&mut T` | 아니오 |

## 함수와 소유권

함수에 값을 넘기면 대입과 똑같이 이동하거나 복사됩니다. 반환값도 소유권을 호출자에게 넘깁니다.

- 인자로 `String`을 전달하면 함수가 소유권을 가져간다.
- 함수가 값을 돌려주면 소유권이 다시 호출자에게 온다.
- 소유권을 매번 주고받기 번거로우면 다음 장의 **참조(borrowing)**를 사용한다.

## String 사용법으로 보는 소유권

소유권을 가장 쉽게 확인할 수 있는 타입이 `String`이다.

### &str과 String

| | `&str` | `String` |
|---|---|---|
| 저장 위치 | 바이너리(리터럴) 또는 다른 데이터의 일부 | 힙 |
| 소유 | 빌림(참조) | **소유** |
| 크기 변경 | 불가 | 가능 |

```rust
fn main() {
    let a: &str = "hello"; // 리터럴, 변경 불가
    let mut s: String = String::from("hello"); // 힙에 복사해 소유
    s.push_str(", world");
    s.push('!');
    println!("{} / {}", a, s);
}
```

생성 방법은 `String::from("..")`, `"..".to_string()`, `"..".to_owned()`, `String::new()`가 있고 문자열 리터럴에서 만들면 효과는 같다.

### 이동과 복제

`String`은 `Copy`가 아니므로 대입하면 소유권이 이동한다. 둘 다 필요하면 `clone`으로 깊은 복사를 한다.

```rust
fn main() {
    let s1 = String::from("hi");
    let s2 = s1; // 소유권이 s2로 이동
    // println!("{}", s1); // 컴파일 오류: s1은 더 이상 유효하지 않음
    println!("{}", s2);

    let s3 = s2.clone(); // 깊은 복사
    println!("{} {}", s2, s3);
}
```

### 함수에 전달: 이동과 빌림

```rust
fn take(s: String) {
    println!("{}", s);
} // 여기서 s가 해제된다

fn length(s: &str) -> usize {
    s.len()
}

fn shout(s: &mut String) {
    s.push_str("!!");
}

fn add_suffix(mut s: String) -> String {
    s.push_str("_v2");
    s // 반환하며 소유권을 호출자에게 돌려줌
}

fn main() {
    let mut name = String::from("rust");

    println!("{}", length(&name)); // 빌림: name을 계속 사용할 수 있다
    shout(&mut name); // 가변 빌림
    println!("{}", name);

    let name = add_suffix(name); // 소유권을 넘겼다가 돌려받음
    println!("{}", name);

    take(name); // 소유권 이동
    // println!("{}", name); // 오류: 이미 이동됨
}
```

읽기만 하는 함수는 `&String`보다 `&str`을 받는 편이 범용적이다. `&String`은 `&str`로 자동 변환되므로 리터럴과 `String`을 모두 넘길 수 있다.

### 자주 쓰는 메서드와 결합

```rust
fn main() {
    let s = String::from("Hello Rust");
    println!("{}", s.len()); // 바이트 길이
    println!("{}", s.contains("Rust"));
    println!("{}", s.replace("Rust", "러스트"));
    println!("{}", s.to_uppercase());
    println!("{}", "  공백  ".trim());

    let a = format!("{}-{}", "a", "b"); // 소유권을 가져가지 않는 결합
    let b = String::from("a") + "b"; // + 는 왼쪽 String의 소유권을 가져감
    println!("{} {}", a, b);
}
```

여러 값을 합칠 때는 `format!`이 편하다.

### 슬라이스와 한글

슬라이스는 원본을 빌리므로, 슬라이스가 살아 있는 동안에는 원본을 수정할 수 없다.

```rust
fn main() {
    let mut s = String::from("hello world");
    let w = &s[0..5]; // s를 빌림
    // s.clear(); // 오류: w가 s를 빌리는 중
    println!("{}", w);
    s.clear(); // w를 더 쓰지 않으므로 가능
    println!("[{}]", s);
}
```

문자열은 UTF-8이라 인덱스는 **바이트 단위**이며 한글은 글자당 3바이트다. 글자 경계가 아닌 위치에서 자르면 패닉이 발생한다.

```rust
fn main() {
    let k = "안녕";
    println!("{}", &k[0..3]); // "안"
    // &k[0..2] // 패닉: 글자 경계가 아님
    for c in k.chars() {
        println!("{}", c); // 글자 단위 순회
    }
}
```

## 흔한 함정

- 반복문 안에서 `for s in vec`처럼 벡터를 직접 순회하면 벡터가 이동되어 이후에 쓸 수 없다. `for s in &vec`를 사용한다.
- 구조체 필드 일부를 이동하면 구조체 전체를 쓸 수 없는 부분 이동이 일어난다.
- 불필요한 `clone`은 성능을 해친다. 먼저 참조로 해결할 수 있는지 확인한다.
- 클로저가 `move` 키워드로 값을 캡처하면 원래 변수는 사용할 수 없다.

## 완전한 예제

이동, 복제, `Copy`, 소유권 반환을 한 번에 확인하는 프로그램입니다.

```rust
fn takes_ownership(s: String) -> usize {
    s.len()
}

fn gives_back(s: String) -> String {
    let mut s = s;
    s.push('!');
    s
}

fn main() {
    let a = String::from("hello");
    let b = a.clone();
    println!("a = {a}, b = {b}");

    let n = takes_ownership(a);
    println!("길이 = {n}");

    let c = gives_back(b);
    println!("c = {c}");

    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_is_returned() {
        assert_eq!(takes_ownership(String::from("rust")), 4);
    }

    #[test]
    fn ownership_round_trip() {
        assert_eq!(gives_back(String::from("hi")), "hi!");
    }

    #[test]
    fn clone_is_independent() {
        let a = String::from("x");
        let mut b = a.clone();
        b.push('y');
        assert_eq!(a, "x");
        assert_eq!(b, "xy");
    }
}
```

## Drop과 스코프 예제

`Drop` 트레이트를 구현하면 값이 정리되는 순간을 관찰할 수 있습니다. 변수는 선언의 **역순**으로 정리됩니다.

```rust
use std::cell::RefCell;

struct Guard<'a> {
    name: &'static str,
    log: &'a RefCell<Vec<String>>,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("drop {}", self.name));
    }
}

fn run(log: &RefCell<Vec<String>>) {
    let _first = Guard { name: "first", log };
    let _second = Guard { name: "second", log };
    log.borrow_mut().push("end of scope".to_string());
}

fn main() {
    let log = RefCell::new(Vec::new());
    run(&log);
    for line in log.borrow().iter() {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_in_reverse_order() {
        let log = RefCell::new(Vec::new());
        run(&log);
        assert_eq!(
            *log.borrow(),
            vec!["end of scope", "drop second", "drop first"]
        );
    }

    #[test]
    fn explicit_drop_runs_immediately() {
        let log = RefCell::new(Vec::new());
        let g = Guard { name: "g", log: &log };
        drop(g);
        assert_eq!(*log.borrow(), vec!["drop g"]);
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 ownership.rs
.\ownership.exe
rustc --edition=2024 --test ownership.rs
.\ownership.exe
```

## 참고 자료

- [The Rust Book - Understanding Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [Rust By Example - Ownership and moves](https://doc.rust-lang.org/rust-by-example/scope/move.html)
- [std::ops::Drop](https://doc.rust-lang.org/std/ops/trait.Drop.html)
- [std::marker::Copy](https://doc.rust-lang.org/std/marker/trait.Copy.html)
