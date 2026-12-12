# 참조와 빌림(Borrowing)

값의 소유권을 넘기지 않고 잠시 빌려 쓰는 기능이 참조(reference)입니다. 참조에는 읽기 전용인 `&T`와 수정 가능한 `&mut T`가 있으며, 컴파일러의 **빌림 검사기(borrow checker)**가 데이터 경합과 댕글링 포인터를 컴파일 시점에 막아 줍니다. 이 장에서는 빌림 규칙, 가변 참조, 수명(lifetime)의 기초를 다룹니다.

## 공유 참조 `&T`

`&value`로 참조를 만들면 소유권은 그대로 원래 변수에 남습니다. 참조를 받은 함수는 값을 읽을 수 있지만 소유하지는 않으므로 함수가 끝나도 값이 해제되지 않습니다.

- 공유 참조는 동시에 여러 개 만들 수 있다.
- 공유 참조가 살아 있는 동안 원본을 수정할 수 없다.
- `&T`는 `Copy`이므로 자유롭게 복사해 전달할 수 있다.

## 가변 참조 `&mut T`

값을 수정하려면 변수가 `mut`이어야 하고, `&mut value`로 가변 참조를 만듭니다.

## 빌림 규칙

| 상황 | 허용 여부 |
| --- | --- |
| `&T` 여러 개 동시 존재 | 허용 |
| `&mut T` 하나만 존재 | 허용 |
| `&T`와 `&mut T` 동시 존재 | 금지 |
| `&mut T` 두 개 동시 존재 | 금지 |

한마디로 **"여러 명이 읽거나, 한 명만 쓰거나"** 입니다. 이 규칙은 반복 중 컬렉션 수정 같은 버그도 막아 줍니다.

```rust,ignore
fn main() {
    let mut s = String::from("hi");
    let r1 = &s;
    let r2 = &mut s; // 컴파일 오류: r1이 아직 사용되므로 가변 빌림 불가
    r2.push('!');
    println!("{r1}");
}
```

## NLL: 참조의 유효 범위

참조의 수명은 스코프 끝이 아니라 **마지막으로 사용된 지점**까지입니다(Non-Lexical Lifetimes). 그래서 공유 참조를 다 쓴 뒤에는 같은 스코프에서 가변 참조를 만들 수 있습니다.

## 댕글링 참조 방지

지역 변수에 대한 참조를 반환하면 변수가 사라진 뒤 참조만 남게 됩니다. Rust는 이를 컴파일 오류로 처리합니다.

```rust,ignore
fn dangle() -> &String { // 컴파일 오류: missing lifetime specifier
    let s = String::from("hello");
    &s
}
```

해결책은 소유권을 반환(`String`)하는 것입니다.

## 수명(lifetime) 기초

수명 표기 `'a`는 참조들이 서로 얼마나 오래 유효한지를 컴파일러에게 알려 주는 이름표입니다. 값을 바꾸지 않고 관계만 기술합니다. 입력 참조가 둘 이상이고 반환 참조가 어느 쪽에서 왔는지 모호할 때 명시해야 합니다. 단일 입력 참조는 수명 생략 규칙이 자동으로 처리합니다.

## 흔한 함정

- `let first = &v[0]; v.push(4);` 처럼 참조를 쥔 채 벡터를 수정하면 재할당으로 참조가 무효화될 수 있어 오류가 난다.
- 가변 참조를 불필요하게 길게 들고 있으면 다른 코드가 빌릴 수 없다. 범위를 `{}`로 좁힌다.
- 함수 인자는 `&String`보다 `&str`, `&Vec<T>`보다 `&[T]`를 받는 편이 범용적이다.
- 내부 가변성이 필요하면 `Cell`, `RefCell` 등을 쓰되, 규칙 검사가 런타임으로 옮겨진다는 점을 기억한다.

## 완전한 예제

```rust
fn length(s: &str) -> usize {
    s.len()
}

fn append_world(s: &mut String) {
    s.push_str(", world");
}

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let mut greeting = String::from("hello");
    println!("길이 = {}", length(&greeting));

    append_world(&mut greeting);
    println!("{greeting}");

    let r1 = &greeting;
    let r2 = &greeting;
    println!("{r1} / {r2}");

    println!("longest = {}", longest("abc", "de"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_borrows() {
        let s = String::from("rust");
        assert_eq!(length(&s), 4);
        assert_eq!(s, "rust");
    }

    #[test]
    fn mutation_through_reference() {
        let mut s = String::from("a");
        append_world(&mut s);
        assert_eq!(s, "a, world");
    }

    #[test]
    fn longest_picks_longer() {
        assert_eq!(longest("abc", "de"), "abc");
        assert_eq!(longest("a", "de"), "de");
    }
}
```

## 가변 참조와 NLL 예제

```rust
fn push_twice(v: &mut Vec<i32>, x: i32) {
    v.push(x);
    v.push(x);
}

fn sum(v: &[i32]) -> i32 {
    v.iter().sum()
}

fn main() {
    let mut v = vec![1];
    let total_before = sum(&v);
    push_twice(&mut v, 5);
    let first = &v[0];
    println!("before = {total_before}, first = {first}");
    v.push(9); // first는 이미 마지막으로 사용되었으므로 가능
    println!("after = {}", sum(&v));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_twice_adds_two() {
        let mut v = vec![];
        push_twice(&mut v, 3);
        assert_eq!(v, vec![3, 3]);
    }

    #[test]
    fn sum_of_slice() {
        assert_eq!(sum(&[1, 2, 3]), 6);
        assert_eq!(sum(&[]), 0);
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 borrowing.rs
.\borrowing.exe
rustc --edition=2024 --test borrowing.rs
.\borrowing.exe
```

## 참고 자료

- [The Rust Book - References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [The Rust Book - Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Rust By Example - Borrowing](https://doc.rust-lang.org/rust-by-example/scope/borrow.html)
- [Rust By Example - Lifetimes](https://doc.rust-lang.org/rust-by-example/scope/lifetime.html)
