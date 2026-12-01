# 클로저와 이터레이터

클로저는 **주변 환경의 변수를 캡처할 수 있는 익명 함수**이고, 이터레이터는 **값의 시퀀스를 하나씩 꺼내는 추상화**입니다. 둘을 조합하면 반복문보다 짧고 의도가 분명한 데이터 처리 코드를 작성할 수 있으며, 성능은 손으로 쓴 반복문과 거의 같습니다. 이 장에서는 클로저 문법과 캡처 방식(`Fn`, `FnMut`, `FnOnce`), `Iterator` 트레이트와 어댑터, 반복문과의 성능 비교를 설명합니다.

## 클로저 문법

클로저는 `|매개변수| 본문` 형태입니다. 타입은 대개 추론되며, 본문이 한 식이면 중괄호를 생략할 수 있습니다.

```rust,ignore
let add_one = |x: i32| -> i32 { x + 1 };
let add_two = |x| x + 2;
let say = || println!("안녕");
```

클로저의 타입 추론은 **첫 사용에서 고정**됩니다. 같은 클로저를 서로 다른 타입으로 호출하면 오류가 납니다.

## 환경 캡처와 Fn, FnMut, FnOnce

클로저는 본문에서 하는 일에 따라 변수를 **불변 참조, 가변 참조, 소유권 이동** 중 가장 약한 방식으로 캡처하고, 이에 따라 다음 트레이트 중 일부를 자동 구현합니다.

| 트레이트 | 호출 가능 횟수 | 캡처 방식 | 예 |
| --- | --- | --- | --- |
| `Fn` | 여러 번 | 불변 참조 | 값을 읽기만 함 |
| `FnMut` | 여러 번 | 가변 참조 | 캡처한 카운터를 증가시킴 |
| `FnOnce` | 한 번 | 소유권 이동 | 캡처한 `String`을 반환하거나 `drop` |

모든 클로저는 `FnOnce`이고, 값을 옮기지 않으면 `FnMut`, 변경도 하지 않으면 `Fn`입니다. 함수 매개변수에서는 **가장 느슨한 바운드**(`FnOnce` → `FnMut` → `Fn` 순으로 요구가 강해짐)를 선택하는 것이 호출자에게 유리합니다.

`move` 키워드는 클로저가 사용하는 모든 값을 **강제로 이동**시킵니다. 스레드에 클로저를 넘기거나 클로저를 함수에서 반환할 때 필요합니다.

```rust,ignore
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}
fn make_boxed(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x * n)
}
```

## Iterator 트레이트

`Iterator`는 `type Item`과 `fn next(&mut self) -> Option<Self::Item>`만 구현하면 됩니다. 나머지 수십 개의 메서드는 기본 구현으로 제공됩니다. 컬렉션에서 이터레이터를 얻는 방법은 세 가지입니다.

| 메서드 | 항목 타입 | 비고 |
| --- | --- | --- |
| `iter()` | `&T` | 컬렉션을 빌림 |
| `iter_mut()` | `&mut T` | 가변으로 빌림 |
| `into_iter()` | `T` | 소유권을 가져감 |

이터레이터는 **지연(lazy)** 평가됩니다. `map`이나 `filter`를 호출해도 소비자(`collect`, `sum`, `for` 등)가 값을 요청하기 전에는 아무 일도 일어나지 않습니다.

## 어댑터와 소비자

| 종류 | 메서드 예 |
| --- | --- |
| 어댑터(이터레이터를 반환) | `map`, `filter`, `enumerate`, `zip`, `take`, `skip`, `rev`, `chain`, `flat_map`, `take_while` |
| 소비자(값을 반환) | `collect`, `sum`, `product`, `count`, `min`, `max`, `fold`, `any`, `all`, `find`, `position` |

`collect`는 목적 타입을 알아야 하므로 `Vec<_>`처럼 타입을 지정하거나 터보피시 `collect::<Vec<_>>()`를 씁니다. `Result`의 이터레이터는 `collect::<Result<Vec<_>, _>>()`로 첫 오류에서 멈추는 수집이 가능합니다.

## 반복문과 이터레이터의 성능 비교

이터레이터 체인은 컴파일 시 단형성화와 인라이닝으로 **직접 작성한 `for` 루프와 같은 기계어**로 최적화되는 경우가 대부분입니다(제로 비용 추상화). 경계 검사가 사라져 오히려 더 빠를 수도 있습니다. 따라서 성능 때문에 인덱스 루프를 선호할 필요는 없고, 읽기 쉬운 쪽을 선택하되 병목은 `--release`로 측정해 판단하세요.

## 흔한 실수

- 소비자 없이 `map`만 호출해서 아무 일도 일어나지 않는다(경고 `unused` 발생).
- `iter()`가 `&T`를 주기 때문에 `filter`의 클로저 인자가 `&&T`가 되어 비교가 헷갈린다. `|&&x|`, `copied()`를 활용하세요.
- `FnMut` 클로저를 `let`으로 바인딩할 때 `mut`을 빼먹는다.
- `move` 클로저가 값을 가져간 뒤 원래 변수를 사용한다.

## 완전한 예제

클로저 캡처 3종류와 `move`, 클로저를 인자와 반환값으로 쓰는 예입니다.

```rust
fn apply<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 {
    f(v)
}

fn apply_twice_mut<F: FnMut()>(mut f: F) {
    f();
    f();
}

fn consume<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_multiplier(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x * n)
}

fn main() {
    let offset = 10;
    println!("{}", apply(|x| x + offset, 5)); // Fn: 읽기만

    let mut count = 0;
    apply_twice_mut(|| count += 1); // FnMut: 변경
    println!("count = {}", count);

    let name = String::from("러스트");
    let greeting = consume(move || name + "!"); // FnOnce: 소유권 이동
    println!("{}", greeting);

    let add5 = make_adder(5);
    let times3 = make_multiplier(3);
    println!("{} {}", add5(1), times3(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fn_captures_by_ref() {
        let k = 3;
        assert_eq!(apply(|x| x * k, 4), 12);
    }

    #[test]
    fn fn_mut_changes_state() {
        let mut n = 0;
        apply_twice_mut(|| n += 5);
        assert_eq!(n, 10);
    }

    #[test]
    fn fn_once_moves() {
        let s = String::from("a");
        assert_eq!(consume(move || s + "b"), "ab");
    }

    #[test]
    fn returned_closures() {
        assert_eq!(make_adder(2)(3), 5);
        assert_eq!(make_multiplier(2)(3), 6);
    }
}
```

## 이터레이터 어댑터 활용

`map`/`filter`/`collect`/`fold`와 직접 구현한 `Iterator`를 함께 사용합니다.

```rust
struct Fibonacci {
    a: u64,
    b: u64,
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let r = self.a;
        self.a = self.b;
        self.b += r;
        Some(r)
    }
}

fn even_squares(v: &[i32]) -> Vec<i32> {
    v.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).collect()
}

fn parse_all(items: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
    items.iter().map(|s| s.parse::<i32>()).collect()
}

fn word_lengths(text: &str) -> Vec<(String, usize)> {
    text.split_whitespace()
        .map(|w| (w.to_string(), w.chars().count()))
        .collect()
}

fn main() {
    println!("{:?}", even_squares(&[1, 2, 3, 4]));
    let fib: Vec<u64> = Fibonacci { a: 0, b: 1 }.take(10).collect();
    println!("{:?}", fib);
    println!("{:?}", parse_all(&["1", "2"]));
    println!("{:?}", parse_all(&["1", "x"]).is_err());
    println!("{:?}", word_lengths("rust 러스트"));
    let total: i32 = (1..=5).fold(0, |acc, x| acc + x);
    println!("{}", total);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fib_first_values() {
        let v: Vec<u64> = Fibonacci { a: 0, b: 1 }.take(7).collect();
        assert_eq!(v, vec![0, 1, 1, 2, 3, 5, 8]);
    }

    #[test]
    fn even_squares_filters() {
        assert_eq!(even_squares(&[1, 2, 3, 4]), vec![4, 16]);
    }

    #[test]
    fn collect_into_result() {
        assert_eq!(parse_all(&["1", "2"]).unwrap(), vec![1, 2]);
        assert!(parse_all(&["1", "x"]).is_err());
    }

    #[test]
    fn word_lengths_counts_chars() {
        assert_eq!(word_lengths("a 러스트"), vec![("a".to_string(), 1), ("러스트".to_string(), 3)]);
    }
}
```

## for 루프와 이터레이터 체인 비교

두 방식은 같은 결과를 내며, 체인 쪽이 의도를 더 직접 드러냅니다.

```rust
fn sum_even_squares_loop(v: &[u64]) -> u64 {
    let mut total = 0;
    for i in 0..v.len() {
        if v[i] % 2 == 0 {
            total += v[i] * v[i];
        }
    }
    total
}

fn sum_even_squares_iter(v: &[u64]) -> u64 {
    v.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum()
}

fn main() {
    let data: Vec<u64> = (1..=1000).collect();
    println!("{}", sum_even_squares_loop(&data));
    println!("{}", sum_even_squares_iter(&data));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_styles_agree() {
        let data: Vec<u64> = (1..=100).collect();
        assert_eq!(sum_even_squares_loop(&data), sum_even_squares_iter(&data));
        assert_eq!(sum_even_squares_iter(&[1, 2, 3, 4]), 20);
        assert_eq!(sum_even_squares_iter(&[]), 0);
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 closures-iterators.rs
.\closures-iterators.exe

rustc --edition=2024 --test closures-iterators.rs
.\closures-iterators.exe

# 성능은 최적화 빌드로 비교
rustc --edition=2024 -O closures-iterators.rs
```

## 참고 자료

- [The Rust Book - 클로저](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [The Rust Book - 이터레이터](https://doc.rust-lang.org/book/ch13-02-iterators.html)
- [The Rust Book - 성능 비교](https://doc.rust-lang.org/book/ch13-04-performance.html)
- [Rust By Example - Closures](https://doc.rust-lang.org/rust-by-example/fn/closures.html)
- [std::iter::Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
