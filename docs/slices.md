# 슬라이스

슬라이스(slice)는 컬렉션의 연속된 일부 구간을 소유권 없이 참조하는 타입입니다. 문자열 슬라이스 `&str`과 배열·벡터 슬라이스 `&[T]`가 대표적이며, 포인터와 길이를 가진 "뚱뚱한 포인터(fat pointer)"로 표현됩니다. 이 장에서는 범위 문법, UTF-8 문자열 슬라이싱의 주의점, 슬라이스 메서드를 다룹니다.

## 범위 문법

| 표기 | 의미 |
| --- | --- |
| `&v[1..3]` | 인덱스 1 이상 3 미만 |
| `&v[..3]` | 처음부터 3 미만 |
| `&v[2..]` | 2부터 끝까지 |
| `&v[..]` | 전체 |
| `&v[1..=3]` | 1 이상 3 이하 |

범위가 길이를 벗어나거나 시작이 끝보다 크면 런타임에 패닉이 발생합니다. 실패를 값으로 다루고 싶다면 `get(1..3)`을 사용하면 `Option`이 반환됩니다.

## 왜 슬라이스인가

인덱스(`usize`)만 돌려주는 방식은 원본이 바뀌어도 인덱스가 그대로 남아 버그가 생깁니다. 슬라이스는 원본에 대한 빌림이므로, 슬라이스가 살아 있는 동안 원본을 수정하려 하면 컴파일 오류가 납니다.

```rust,ignore
fn main() {
    let mut s = String::from("hello world");
    let word = &s[0..5];
    s.clear(); // 컴파일 오류: word가 s를 빌리고 있음
    println!("{word}");
}
```

## 문자열 슬라이스 `&str`

- 문자열 리터럴의 타입이 `&'static str`이다.
- `String`은 `&s[..]` 또는 자동 역참조(deref)로 `&str`이 된다.
- 문자열은 UTF-8이므로 인덱스는 **바이트 위치**이다. 한글은 한 글자가 3바이트이다.
- 글자 경계가 아닌 위치로 자르면 패닉이 난다. `is_char_boundary`로 확인하거나 `chars()`를 사용한다.
- 함수 매개변수는 `&String` 대신 `&str`로 받으면 리터럴과 `String` 모두 받을 수 있다.

## 배열·벡터 슬라이스 `&[T]`

`&[T]`는 배열, `Vec<T>` 어디서든 얻을 수 있습니다. 가변 슬라이스 `&mut [T]`로는 요소를 제자리에서 수정할 수 있습니다. 유용한 메서드는 다음과 같습니다.

| 메서드 | 설명 |
| --- | --- |
| `len`, `is_empty` | 길이 확인 |
| `first`, `last` | 처음/마지막 요소 (`Option`) |
| `split_at(n)` | 두 슬라이스로 분할 |
| `chunks(n)` | n개씩 묶어 순회 |
| `windows(n)` | 겹치는 n개 창 순회 |
| `iter().rev()` | 역순 순회 |
| `contains`, `starts_with` | 포함 검사 |
| `sort`, `reverse` | `&mut [T]`에서 제자리 정렬/반전 |

## 패턴 매칭과 슬라이스

슬라이스는 패턴으로 분해할 수 있습니다. `[first, .., last]`, `[head, rest @ ..]` 같은 형태로 재귀적 처리나 경계 검사를 간결하게 쓸 수 있습니다.

## 흔한 함정

- 한글 등 멀티바이트 문자열을 바이트 인덱스로 자르면 패닉이 난다.
- 슬라이스는 소유권이 없으므로 함수에서 지역 `Vec`의 슬라이스를 반환할 수 없다.
- `&v[a..b]`의 `a > b`는 패닉이다. 외부 입력은 `get`으로 검증한다.
- 빈 슬라이스에 `[0]`으로 접근하면 패닉이므로 `first()`를 쓴다.

## 완전한 예제

```rust
fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

fn sum_slice(v: &[i32]) -> i32 {
    match v {
        [] => 0,
        [head, rest @ ..] => head + sum_slice(rest),
    }
}

fn main() {
    let text = String::from("hello rust world");
    println!("첫 단어 = {}", first_word(&text));

    let hangul = "안녕하세요";
    println!("앞 두 글자 = {}", &hangul[..6]);

    let numbers = [1, 2, 3, 4, 5];
    println!("합계 = {}", sum_slice(&numbers[1..4]));
    for w in numbers.windows(2) {
        println!("window = {w:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_works() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("single"), "single");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn sum_of_subslice() {
        assert_eq!(sum_slice(&[1, 2, 3, 4, 5][1..4]), 9);
        assert_eq!(sum_slice(&[]), 0);
    }

    #[test]
    fn korean_bytes() {
        assert_eq!(&"안녕"[..3], "안");
        assert!(!"안녕".is_char_boundary(1));
    }
}
```

## 가변 슬라이스와 분할 예제

```rust
fn reverse_in_place(v: &mut [i32]) {
    let n = v.len();
    for i in 0..n / 2 {
        v.swap(i, n - 1 - i);
    }
}

fn halves(v: &[i32]) -> (&[i32], &[i32]) {
    v.split_at(v.len() / 2)
}

fn main() {
    let mut v = vec![1, 2, 3, 4, 5, 6];
    reverse_in_place(&mut v[..4]);
    println!("{v:?}");
    let (a, b) = halves(&v);
    println!("{a:?} | {b:?}");
    println!("범위 밖: {:?}", v.get(10..12));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_subrange_only() {
        let mut v = vec![1, 2, 3, 4, 5, 6];
        reverse_in_place(&mut v[..4]);
        assert_eq!(v, vec![4, 3, 2, 1, 5, 6]);
    }

    #[test]
    fn split_halves() {
        let v = [1, 2, 3, 4, 5];
        let (a, b) = halves(&v);
        assert_eq!(a, &[1, 2]);
        assert_eq!(b, &[3, 4, 5]);
    }

    #[test]
    fn get_out_of_range_is_none() {
        let v = [1, 2, 3];
        assert!(v.get(2..5).is_none());
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 slices.rs
.\slices.exe
rustc --edition=2024 --test slices.rs
.\slices.exe
```

## 참고 자료

- [The Rust Book - The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
- [Rust By Example - Arrays and Slices](https://doc.rust-lang.org/rust-by-example/primitives/array.html)
- [std::slice 모듈](https://doc.rust-lang.org/std/slice/index.html)
- [std::primitive::str](https://doc.rust-lang.org/std/primitive.str.html)
