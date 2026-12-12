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

```rust,ignore
let id = |x| x;
let a = id(5);        // 매개변수 타입이 i32로 고정
let b = id("문자열");  // 오류 E0308: expected integer, found &str
```

각 클로저는 **자신만의 고유한 익명 타입**을 가집니다. 본문이 같아도 두 클로저는 서로 다른 타입이므로, 변수에 담아 바꿔 끼우거나 `Vec`에 섞어 담으려면 `Box<dyn Fn>`이 필요합니다. 환경을 캡처하지 않는 클로저는 **함수 포인터**(`fn(i32) -> i32`)로도 변환되므로, 일반 함수와 클로저를 같은 매개변수에 넘길 수 있습니다.

```rust,ignore
fn double(x: i32) -> i32 { x * 2 }

fn apply_fn_ptr(f: fn(i32) -> i32, v: i32) -> i32 { f(v) }

apply_fn_ptr(double, 3);       // 함수 이름 그대로 전달
apply_fn_ptr(|x| x + 1, 3);    // 캡처 없는 클로저도 가능
// let k = 10; apply_fn_ptr(|x| x + k, 3); // 오류: 캡처가 있으면 fn 포인터가 될 수 없음
```

`map(double)`, `map(String::from)`, `map(Some)`처럼 **함수·메서드·열거형 생성자 이름을 클로저 대신** 바로 넘기면 코드가 더 간결해집니다.

## 환경 캡처와 Fn, FnMut, FnOnce

클로저는 본문에서 하는 일에 따라 변수를 **불변 참조, 가변 참조, 소유권 이동** 중 가장 약한 방식으로 캡처하고, 이에 따라 다음 트레이트 중 일부를 자동 구현합니다.

| 트레이트 | 호출 가능 횟수 | 캡처 방식 | 예 |
| --- | --- | --- | --- |
| `Fn` | 여러 번 | 불변 참조 | 값을 읽기만 함 |
| `FnMut` | 여러 번 | 가변 참조 | 캡처한 카운터를 증가시킴 |
| `FnOnce` | 한 번 | 소유권 이동 | 캡처한 `String`을 반환하거나 `drop` |

모든 클로저는 `FnOnce`이고, 값을 옮기지 않으면 `FnMut`, 변경도 하지 않으면 `Fn`입니다. 함수 매개변수에서는 **가장 느슨한 바운드**(`FnOnce` → `FnMut` → `Fn` 순으로 요구가 강해짐)를 선택하는 것이 호출자에게 유리합니다.

`move` 키워드는 클로저가 사용하는 모든 값을 **강제로 이동**시킵니다. 스레드에 클로저를 넘기거나 클로저를 함수에서 반환할 때 필요합니다.

- `move`는 `Copy` 타입(`i32` 등)을 **복사**하므로 원본을 계속 쓸 수 있습니다. `String`·`Vec`처럼 `Copy`가 아니면 원본을 더 쓸 수 없습니다.
- `move`는 호출 횟수와 무관합니다. 소유권을 가져온 값을 본문에서 읽기만 하면 여전히 `Fn`입니다. 트레이트는 **본문에서 값을 어떻게 쓰는가**로 정해지고, `move`는 **어떻게 가져오는가**만 정합니다.
- 2021 에디션부터 클로저는 구조체 **필드 단위로 분리 캡처**합니다. `p.name`만 쓰면 `p.age`는 계속 자유롭게 쓸 수 있습니다.
- 클로저가 가변 참조를 캡처하는 동안에는 원본 변수를 다른 곳에서 쓸 수 없습니다. 클로저의 마지막 사용이 끝나면(NLL) 다시 쓸 수 있습니다.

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

### for 루프의 정체: IntoIterator

`for x in expr`는 `IntoIterator::into_iter(expr)`를 호출해 이터레이터를 만든 뒤 `next()`가 `None`을 돌려줄 때까지 반복하는 문법 설탕입니다. 그래서 `for`에는 이터레이터뿐 아니라 `Vec`, 배열, 범위, `&Vec<T>`, `&mut Vec<T>`를 모두 쓸 수 있습니다.

| `for` 대상 | 항목 타입 | 원본 |
| --- | --- | --- |
| `for x in v` | `T` | 이동되어 이후 사용 불가 |
| `for x in &v` | `&T` | 그대로 사용 가능 |
| `for x in &mut v` | `&mut T` | 반복이 끝나면 사용 가능 |

직접 만든 타입도 `IntoIterator`를 구현하면 `for`에 쓸 수 있습니다. 함수 매개변수에서 `impl IntoIterator<Item = i32>`를 받으면 `Vec`, 배열, 이터레이터를 모두 받는 유연한 API가 됩니다.

### 양방향·정확한 크기·단방향 이터레이터

- `DoubleEndedIterator`: 뒤에서도 꺼낼 수 있어 `rev()`, `next_back()`을 쓸 수 있습니다(`Vec`, 슬라이스, 범위).
- `ExactSizeIterator`: 남은 개수를 알고 있어 `len()`을 쓸 수 있습니다.
- `size_hint()`: 남은 개수의 (최소, 최대) 추정치로, `collect`가 메모리를 미리 확보하는 데 쓰입니다.
- `Peekable`: `peekable()`로 만들면 `peek()`으로 **다음 값을 소비하지 않고 미리** 볼 수 있어, 토큰 분석 같은 파서에 유용합니다.

## 어댑터와 소비자

| 종류 | 메서드 예 |
| --- | --- |
| 어댑터(이터레이터를 반환) | `map`, `filter`, `enumerate`, `zip`, `take`, `skip`, `rev`, `chain`, `flat_map`, `take_while` |
| 소비자(값을 반환) | `collect`, `sum`, `product`, `count`, `min`, `max`, `fold`, `any`, `all`, `find`, `position` |

`collect`는 목적 타입을 알아야 하므로 `Vec<_>`처럼 타입을 지정하거나 터보피시 `collect::<Vec<_>>()`를 씁니다. `Result`의 이터레이터는 `collect::<Result<Vec<_>, _>>()`로 첫 오류에서 멈추는 수집이 가능합니다. `Option`도 마찬가지로 `collect::<Option<Vec<_>>>()`는 첫 `None`에서 멈춥니다.

더 자주 쓰는 메서드를 용도별로 정리하면 다음과 같습니다.

| 용도 | 메서드 | 설명 |
| --- | --- | --- |
| 변환 + 거르기 | `filter_map` | 클로저가 `Option`을 반환, `Some`만 모음 |
| 중첩 펼치기 | `flatten`, `flat_map` | 이터레이터/`Option`의 안쪽 값을 한 줄로 |
| 상태 유지 | `scan` | 누적 상태를 갖고 항목을 변환 |
| 엿보기 | `inspect` | 값을 바꾸지 않고 디버깅 출력 |
| 앞에서 건너뛰기 | `skip_while`, `step_by` | 조건/간격으로 건너뜀 |
| 묶기 | `zip`, `unzip`, `chunks`, `windows` | 두 시퀀스 결합·분리, 슬라이스 조각 |
| 복사 | `copied`, `cloned` | `&T`를 `T`로 (각각 `Copy`, `Clone` 필요) |
| 최댓값/최솟값 | `max_by_key`, `min_by`, `max_by` | 기준 함수로 비교 (`f64`는 `partial_cmp` 필요) |
| 나누기 | `partition` | 조건에 따라 두 컬렉션으로 |
| 접기 | `fold`, `try_fold`, `reduce` | 누적, 오류 시 중단, 초깃값 없는 누적 |
| 생성 | `repeat`, `once`, `from_fn`, `successors` | 이터레이터를 직접 만들기 |

`scan`과 `fold`의 차이(중간 결과 vs 최종 값, `None`으로 중단하기)는 아래 "참고: Rust 이터레이터에서 `scan()`과 `fold()` 차이" 절에서 예제로 자세히 다룹니다.

`sum`·`product`·`count`처럼 **전체를 소비하는 소비자**와 `find`·`any`·`all`·`take_while`처럼 **조건을 만나면 멈추는(단락 평가) 메서드**를 구분하면, 무한 이터레이터(`1..`, `repeat`, `from_fn`)에서 어떤 호출이 안전한지 판단하기 쉽습니다. 무한 이터레이터에 `collect`나 `sum`을 호출하면 끝나지 않습니다.

## 반복문과 이터레이터의 성능 비교

이터레이터 체인은 컴파일 시 단형성화와 인라이닝으로 **직접 작성한 `for` 루프와 같은 기계어**로 최적화되는 경우가 대부분입니다(제로 비용 추상화). 경계 검사가 사라져 오히려 더 빠를 수도 있습니다. 따라서 성능 때문에 인덱스 루프를 선호할 필요는 없고, 읽기 쉬운 쪽을 선택하되 병목은 `--release`로 측정해 판단하세요.

## 흔한 실수

- 소비자 없이 `map`만 호출해서 아무 일도 일어나지 않는다(경고 `unused` 발생).
- `iter()`가 `&T`를 주기 때문에 `filter`의 클로저 인자가 `&&T`가 되어 비교가 헷갈린다. `|&&x|`, `copied()`를 활용하세요.
- `FnMut` 클로저를 `let`으로 바인딩할 때 `mut`을 빼먹는다.
- `move` 클로저가 값을 가져간 뒤 원래 변수를 사용한다.
- `sort_by_key(|x| x.name)`처럼 키 클로저가 소유권이 필요한 값을 반환해 오류가 난다. 참조 대신 `clone()`하거나 `sort_by`를 쓰세요.
- 클로저를 반환할 때 `impl Fn`은 **한 종류만** 반환할 수 있다. `if`/`match`로 서로 다른 클로저를 돌려주려면 `Box<dyn Fn>`을 쓰세요.
- `map` 안에서 부수 효과(출력, 변경)를 수행하고 `collect`를 잊는다. 부수 효과가 목적이면 `for` 루프나 `for_each`가 의도를 더 잘 드러냅니다.
- 이터레이터를 한 번 소비한 뒤 다시 사용하려 한다. 대부분의 이터레이터는 재사용할 수 없으므로 `clone()`하거나 새로 만드세요.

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

## 클로저 저장과 이터레이터 심화 예제

클로저를 구조체에 저장하고, `Box<dyn Fn>`으로 모으고, `IntoIterator`·`Peekable`·`windows`·`partition`·`scan` 등을 함께 사용하는 예입니다.

```rust
use std::collections::HashMap;

// 클로저를 제네릭 필드로 저장 (정적 디스패치)
struct Cache<F: Fn(u64) -> u64> {
    func: F,
    values: HashMap<u64, u64>,
}

impl<F: Fn(u64) -> u64> Cache<F> {
    fn new(func: F) -> Self {
        Cache { func, values: HashMap::new() }
    }

    fn get(&mut self, key: u64) -> u64 {
        if let Some(&v) = self.values.get(&key) {
            return v;
        }
        let v = (self.func)(key);
        self.values.insert(key, v);
        v
    }
}

// 서로 다른 클로저를 한 컬렉션에 (동적 디스패치)
fn pipeline() -> Vec<Box<dyn Fn(i32) -> i32>> {
    vec![Box::new(|x| x + 1), Box::new(|x| x * 2), Box::new(|x| x - 3)]
}

fn run(steps: &[Box<dyn Fn(i32) -> i32>], start: i32) -> i32 {
    steps.iter().fold(start, |acc, f| f(acc))
}

// IntoIterator를 받으면 Vec, 배열, 이터레이터를 모두 받을 수 있다
fn total_len(words: impl IntoIterator<Item = impl AsRef<str>>) -> usize {
    words.into_iter().map(|w| w.as_ref().chars().count()).sum()
}

// 숫자 토큰 묶기: peekable로 다음 문자를 소비하지 않고 확인
fn numbers(text: &str) -> Vec<u32> {
    let mut chars = text.chars().peekable();
    let mut out = Vec::new();
    while let Some(&c) = chars.peek() {
        if let Some(d) = c.to_digit(10) {
            let mut n = d;
            chars.next();
            while let Some(d) = chars.peek().and_then(|c| c.to_digit(10)) {
                n = n * 10 + d;
                chars.next();
            }
            out.push(n);
        } else {
            chars.next();
        }
    }
    out
}

// 이동 평균: windows
fn moving_sum(v: &[i32], n: usize) -> Vec<i32> {
    v.windows(n).map(|w| w.iter().sum()).collect()
}

// 누적 합: scan
fn running_total(v: &[i32]) -> Vec<i32> {
    v.iter()
        .scan(0, |acc, &x| {
            *acc += x;
            Some(*acc)
        })
        .collect()
}

fn main() {
    let mut cache = Cache::new(|n| (1..=n).product());
    println!("{} {}", cache.get(5), cache.get(5));

    println!("{}", run(&pipeline(), 10));
    println!("{}", total_len(["rust", "러스트"]));
    println!("{}", total_len(vec![String::from("ab"), String::from("c")]));
    println!("{:?}", numbers("a12b345 6"));
    println!("{:?}", moving_sum(&[1, 2, 3, 4, 5], 3));
    println!("{:?}", running_total(&[1, 2, 3, 4]));

    let (even, odd): (Vec<i32>, Vec<i32>) = (1..=6).partition(|x| x % 2 == 0);
    println!("{:?} {:?}", even, odd);

    let words = ["apple", "fig", "banana"];
    println!("{:?}", words.iter().max_by_key(|w| w.len()));
    let parsed: Option<Vec<i32>> = ["1", "2", "3"].iter().map(|s| s.parse().ok()).collect();
    println!("{:?}", parsed);
    let powers: Vec<u32> = std::iter::successors(Some(1u32), |&x| x.checked_mul(10)).take(4).collect();
    println!("{:?}", powers);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_calls_function_once_per_key() {
        use std::cell::Cell;
        let calls = Cell::new(0);
        let mut cache = Cache::new(|n| {
            calls.set(calls.get() + 1);
            n * n
        });
        assert_eq!(cache.get(4), 16);
        assert_eq!(cache.get(4), 16);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn boxed_closures_run_in_order() {
        assert_eq!(run(&pipeline(), 10), 19);
        assert_eq!(run(&[], 7), 7);
    }

    #[test]
    fn into_iterator_accepts_many_inputs() {
        assert_eq!(total_len(["rust", "러스트"]), 7);
        assert_eq!(total_len(vec![String::from("ab")]), 2);
    }

    #[test]
    fn peekable_groups_digits() {
        assert_eq!(numbers("a12b345 6"), vec![12, 345, 6]);
        assert!(numbers("abc").is_empty());
    }

    #[test]
    fn windows_scan_partition() {
        assert_eq!(moving_sum(&[1, 2, 3, 4, 5], 3), vec![6, 9, 12]);
        assert_eq!(running_total(&[1, 2, 3, 4]), vec![1, 3, 6, 10]);
        let (even, odd): (Vec<i32>, Vec<i32>) = (1..=6).partition(|x| x % 2 == 0);
        assert_eq!((even, odd), (vec![2, 4, 6], vec![1, 3, 5]));
    }

    #[test]
    fn option_collect_stops_at_none() {
        let ok: Option<Vec<i32>> = ["1", "2"].iter().map(|s| s.parse().ok()).collect();
        let bad: Option<Vec<i32>> = ["1", "x"].iter().map(|s| s.parse().ok()).collect();
        assert_eq!(ok, Some(vec![1, 2]));
        assert_eq!(bad, None);
    }
}
```

실행 결과:

```text
120 120
19
7
3
[12, 345, 6]
[6, 9, 12]
[1, 3, 6, 10]
[2, 4, 6] [1, 3, 5]
Some("banana")
Some([1, 2, 3])
[1, 10, 100, 1000]
```

## 참고: Rust 이터레이터에서 `scan()`과 `fold()` 차이

Rust 이터레이터에서 `scan()`과 `fold()`는 둘 다 **누적 상태(state)를 유지하며 요소를 처리한다**는 점은 같지만, 중간 결과를 매 단계마다 내보내느냐(`scan()`), 아니면 끝까지 계산해 최종 값 하나만 남기느냐(`fold()`)가 핵심 차이입니다.

### 핵심 차이 비교

| 구분 | `scan(초기값, \|상태, 요소\| ...)` | `fold(초기값, \|누적값, 요소\| ...)` |
| --- | --- | --- |
| 반환 타입 | 새 **이터레이터(`Scan`)** (지연 평가, lazy) | **최종 누적 값 `B`** (즉시 소비해 계산 완료) |
| 출력 개수 | 요소마다 갱신된 값을 **하나씩 여러 개** 생성 | 순회를 마친 뒤 **단 하나의 값**만 반환 |
| 클로저 반환값 | `Option<출력값>` (`Some(값)`이면 계속 진행, `None`이면 중단) | 다음 단계에 넘길 **새 누적값 `B`** |
| 중간 중단 가능 여부 | 가능 (`None`을 반환하면 이터레이터 종료) | 불가 (끝까지 순회) |

### 코드로 보는 차이

입력 `[1, 2, 3, 4]`에 대해 누적 합계를 구할 때 어떻게 달라지는지 보면 직관적입니다.

```rust
fn fold_total(nums: &[i32]) -> i32 {
    nums.iter().fold(0, |acc, &x| acc + x)
}

fn scan_running(nums: &[i32]) -> Vec<i32> {
    nums.iter()
        .scan(0, |state, &x| {
            *state += x;
            Some(*state)
        })
        .collect()
}

fn main() {
    let nums = [1, 2, 3, 4];

    // 1. fold(): 최종 누적 합계 '10' 하나만 반환
    let total = fold_total(&nums);
    println!("fold 합계: {total}"); // 10

    // 2. scan(): 매 단계의 누적 합계(1, 3, 6, 10)를 내보내는 이터레이터 반환
    let running_sums = scan_running(&nums);
    println!("scan 누적 합계: {running_sums:?}"); // [1, 3, 6, 10]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_returns_single_value() {
        assert_eq!(fold_total(&[1, 2, 3, 4]), 10);
        assert_eq!(fold_total(&[]), 0);
    }

    #[test]
    fn scan_emits_every_step() {
        assert_eq!(scan_running(&[1, 2, 3, 4]), vec![1, 3, 6, 10]);
        assert!(scan_running(&[]).is_empty());
    }
}
```

```text
fold 합계: 10
scan 누적 합계: [1, 3, 6, 10]
```

### 주의할 점과 선택 기준

- **`scan()`의 클로저는 상태를 직접 수정하고 `Option`을 반환합니다.** `|state, &x|`에서 `state`는 가변 참조(`&mut St`)로 넘어오므로 `*state += x`처럼 상태를 갱신한 뒤, 다음 요소로 흘려보낼 값을 `Some(...)`으로 감싸 돌려줍니다. 중간에 멈추고 싶다면 `None`을 반환하면 됩니다.
- **`fold()`는 최종 집계에 적합합니다.** 합계, 최댓값/최솟값, 컬렉션 조립처럼 **마지막 결과값 하나만 필요할 때**는 `fold()`가 더 단순하고 명확합니다.
- **매 단계 중간값이 필요할 때 `scan()`을 씁니다.** 이동 평균, 누적 잔액 변화, 특정 조건 전까지의 단계별 기록 등을 이터레이터 체인 중간에 만들고 싶을 때 유용합니다.

### scan으로 중간에 멈추기

`scan()` 클로저에서 **`None`을 반환하면 이터레이터가 그 즉시 종료**됩니다. `take_while()`과 달리 **누적 상태(`state`)를 계속 추적하면서 조건을 판단**할 수 있다는 점이 실무에서 유용합니다.

#### 실용 예제: 예산(100원) 내에서 구매 가능한 항목만 누적하기

초기 예산 `100`을 `state`로 두고 항목별 가격을 하나씩 차감하다가, **남은 예산이 부족해지는 항목을 만나는 순간 `None`을 반환해 멈추는 예제**입니다.

```rust
fn affordable(prices: &[i32], budget: i32) -> Vec<i32> {
    // state: 남은 예산
    prices
        .iter()
        .scan(budget, |remaining, &price| {
            if *remaining >= price {
                *remaining -= price;
                Some(*remaining) // 구매 성공 -> 남은 예산 방출 및 계속 진행
            } else {
                None // 예산 부족 -> 순회 즉시 종료
            }
        })
        .collect()
}

fn main() {
    let prices = [30, 45, 20, 50, 10];
    let bought_remaining = affordable(&prices, 100);

    // 30 차감 -> 70, 45 차감 -> 25, 20 차감 -> 5, 다음 50은 예산(5) 초과이므로 중단
    println!("구매 후 남은 예산 기록: {bought_remaining:?}"); // [70, 25, 5]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_at_first_unaffordable_item() {
        assert_eq!(affordable(&[30, 45, 20, 50, 10], 100), vec![70, 25, 5]);
    }

    #[test]
    fn later_cheap_items_are_not_consumed() {
        // 10은 살 수 있지만 앞에서 멈췄으므로 포함되지 않는다
        assert_eq!(affordable(&[200, 10], 100), Vec::<i32>::new());
    }
}
```

```text
구매 후 남은 예산 기록: [70, 25, 5]
```

##### 동작 흐름

1. `30`: 남은 예산 `100 >= 30` → `70`으로 갱신하고 `Some(70)` 반환
2. `45`: 남은 예산 `70 >= 45` → `25`로 갱신하고 `Some(25)` 반환
3. `20`: 남은 예산 `25 >= 20` → `5`로 갱신하고 `Some(5)` 반환
4. `50`: 남은 예산 `5 < 50` → **`None` 반환**, 뒤따르는 `10`은 처리하지 않고 이터레이터 종료

#### take_while()과의 차이점

- `take_while()`은 현재 요소 자체만 보고 조건을 검사하므로 "누적 합계가 한도를 넘었는지" 같은 상태 기반 중단은 번거롭습니다.
- `scan()`은 `state`에 누적 합계, 잔액, 연속 실패 횟수 등을 담아두었다가 **임계값 초과나 한도 도달 시 `None`으로 깔끔하게 끊어낼 수 있습니다**.

> **주의:** `None`을 반환한 그 시점의 요소는 결과에 포함되지 않고, 이후 요소들도 소비되지 않습니다. "예산을 초과한 그 항목 *까지* 포함해 한 번만 초과 기록을 남기고 멈추고 싶다"면 별도의 플래그 상태(`bool`)를 두어 처리할 수 있습니다.

### 한도 초과 항목 1개까지 기록하고 멈추기

`scan()`의 상태를 튜플 `(remaining, exceeded)`로 구성하면 **예산 한도를 처음 초과하는 그 요소까지는 결과에 포함하고, 그다음 요소부터 `None`을 반환해 멈추는 로직**을 구현할 수 있습니다. 예산 `100`에서 `[30, 45, 20, 50, 10]`을 순회할 때:

- `30`, `45`, `20`까지는 예산 이내로 차감됩니다(`remaining`: `70` → `25` → `5`).
- `50`을 만나면 남은 예산(`5`)을 초과하므로 `remaining`을 `-45`로 반영하고 `exceeded = true`로 바꾼 뒤 **이 항목(`50`)을 포함해 출력**합니다.
- 그다음 요소 `10` 차례에는 이미 `exceeded == true`이므로 **`None`을 반환해 즉시 순회를 종료**합니다.

```rust
fn log_until_exceeded(prices: &[i32], budget: i32) -> Vec<(i32, i32)> {
    let exceeded = false;

    // state: (남은 예산, 한도 초과 여부 플래그)
    prices
        .iter()
        .scan((budget, exceeded), |(remaining, exceeded), &price| {
            if *exceeded {
                // 직전 단계에서 이미 한도를 초과했으므로 그다음 요소부터는 중단
                return None;
            }

            *remaining -= price;
            if *remaining < 0 {
                // 이번 요소에서 처음으로 한도를 초과함 -> 이번 항목은 포함하되 플래그를 true로 설정
                *exceeded = true;
            }

            Some((price, *remaining))
        })
        .collect()
}

fn main() {
    let prices = [30, 45, 20, 50, 10];
    let log = log_until_exceeded(&prices, 100);

    for (price, rem) in &log {
        println!("가격: {price}, 반영 후 잔액: {rem}");
    }
    println!("결과 벡터: {log:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_the_first_exceeding_item_then_stops() {
        assert_eq!(
            log_until_exceeded(&[30, 45, 20, 50, 10], 100),
            vec![(30, 70), (45, 25), (20, 5), (50, -45)]
        );
    }

    #[test]
    fn never_exceeding_consumes_everything() {
        assert_eq!(log_until_exceeded(&[10, 20], 100), vec![(10, 90), (20, 70)]);
    }
}
```

```text
가격: 30, 반영 후 잔액: 70
가격: 45, 반영 후 잔액: 25
가격: 20, 반영 후 잔액: 5
가격: 50, 반영 후 잔액: -45
결과 벡터: [(30, 70), (45, 25), (20, 5), (50, -45)]
```

#### 동작 포인트

1. **초기 상태 `(100, false)`**: 아직 한도를 넘지 않은 상태로 시작합니다.
2. **초과 시점 처리**: `*remaining -= price` 후 `*remaining < 0`이 되면 `*exceeded = true`로 바꾸고 `Some((price, *remaining))`을 반환합니다. 즉, **초과를 유발한 그 항목까지 한 번 내보냅니다**.
3. **다음 요소에서 종료**: 다음 요소가 들어올 때 `*exceeded`가 `true`이므로 `None`을 반환해 이터레이터가 멈추고, 뒤따르는 `10`은 처리하지 않습니다.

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
- [std::iter::Iterator::scan](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.scan)
- [std::iter::Iterator::fold](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold)
- [std::iter::Iterator::take_while](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.take_while)
