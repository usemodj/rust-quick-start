# 제어 흐름

프로그램은 위에서 아래로만 실행되지 않는다. 조건에 따라 갈라지고(`if`), 같은 일을 반복한다(`loop`, `while`, `for`). 이 장에서는 Rust의 제어 흐름 구문을 다룬다. 특히 `if`가 식이라는 점, `loop`가 값을 반환할 수 있다는 점, `for`와 범위가 가장 관용적인 반복 방법이라는 점이 핵심이다.

## if / else if / else

```rust,ignore
let number = 7;
if number < 5 {
    println!("작다");
} else if number < 10 {
    println!("중간");
} else {
    println!("크다");
}
```

- 조건은 반드시 `bool`이어야 한다. `if number { }`는 오류다. 다른 언어처럼 0이 거짓으로 취급되지 않는다.
- 조건에 괄호는 필요 없고 중괄호는 필수다.
- 분기가 많아지면 `match`(14장)가 더 읽기 쉬울 수 있다.

### if는 식이다

`if`는 값을 낼 수 있으므로 삼항 연산자가 필요 없다.

```rust,ignore
let label = if score >= 60 { "합격" } else { "불합격" };
```

모든 분기의 **타입이 같아야** 한다. `if c { 5 } else { "five" }`는 오류다. 값으로 쓰는 `if`는 `else`가 필수다.

## 반복

### loop

무한 반복한다. `break`로 빠져나오며 **`break 값`** 으로 반복의 결과를 돌려줄 수 있다.

```rust,ignore
let mut counter = 0;
let result = loop {
    counter += 1;
    if counter == 10 {
        break counter * 2;
    }
};
```

### while

조건이 참인 동안 반복한다.

```rust,ignore
let mut n = 3;
while n > 0 {
    n -= 1;
}
```

### for와 범위

컬렉션이나 범위를 순회하는 가장 안전하고 관용적인 방법이다.

```rust,ignore
for item in [10, 20, 30] { }
for i in 0..5 { }        // 0, 1, 2, 3, 4
for i in 0..=5 { }       // 0 ~ 5 (끝 포함)
for i in (0..5).rev() { }
for (idx, value) in values.iter().enumerate() { }
```

| 범위 | 의미 |
| --- | --- |
| `a..b` | a 이상 b 미만 |
| `a..=b` | a 이상 b 이하 |
| `..b`, `a..` | 한쪽이 열린 범위 (슬라이스에서 사용) |
| `(a..b).rev()` | 역순 |
| `(a..b).step_by(n)` | n 간격 |

`while`로 인덱스를 증가시키며 배열을 순회하면 범위를 벗어나 패닉하기 쉽고 느리다. `for`는 경계 검사를 필요로 하지 않아 안전하다.

## break, continue, 반복 레이블

- `break`: 가장 안쪽 반복을 종료한다.
- `continue`: 현재 회차를 건너뛰고 다음 회차로 간다.
- **레이블**: `'이름:`으로 바깥 반복을 지정해 중첩 반복에서 한 번에 빠져나올 수 있다.

```rust,ignore
'outer: for i in 0..5 {
    for j in 0..5 {
        if i * j == 6 {
            break 'outer;
        }
    }
}
```

레이블은 작은따옴표로 시작하지만 문자 리터럴이 아니다. `for`와 `while`의 `break`는 값을 가질 수 없고(`loop`만 가능), 레이블을 단 `loop`에서는 `break 'label 값`이 가능하다.

### 레이블로 값 반환하기

레이블을 단 `loop`는 그 자체가 표현식이므로 `break '레이블 값`으로 바깥 반복을 종료하면서 값을 돌려주고, 변수로 받아 출력할 수 있다. 안쪽 `loop`의 값 없는 `break;`는 안쪽 반복만 종료한다.

```rust
fn main() {
    // 곱이 30 이상이 되는 첫 (행, 열) 찾기
    let mut row = 1;

    let found = 'outer: loop {
        let mut col = 1;
        loop {
            if row * col >= 30 {
                // 바깥 loop를 종료하면서 값을 반환
                break 'outer (row, col);
            }
            if col >= 10 {
                break; // 안쪽 loop만 종료
            }
            col += 1;
        }
        row += 1;
    };

    println!("찾은 위치: {:?}", found);
    println!("행={}, 열={}", found.0, found.1);
}
```

```text
찾은 위치: (3, 10)
행=3, 열=10
```

값을 반환하는 모든 `break`는 타입이 같아야 한다. 위 예제에서는 `(i32, i32)`이다.

`for`나 `while`을 중첩해 쓸 때는 `break`가 값을 가질 수 없으므로, 바깥 변수에 결과를 담고 레이블로 빠져나온다.

```rust
fn main() {
    let mut result = None;

    'outer: for i in 1..=9 {
        for j in 1..=9 {
            if i * j == 42 {
                result = Some((i, j));
                break 'outer;
            }
        }
    }

    match result {
        Some((i, j)) => println!("{} x {} = 42", i, j),
        None => println!("없음"),
    }
}
```

```text
6 x 7 = 42
```

## 완전한 예제

FizzBuzz, 합계, 소수 판별, 중첩 반복 탈출을 한꺼번에 다룬다.

```rust
fn fizzbuzz(n: u32) -> String {
    if n % 15 == 0 {
        "FizzBuzz".to_string()
    } else if n % 3 == 0 {
        "Fizz".to_string()
    } else if n % 5 == 0 {
        "Buzz".to_string()
    } else {
        n.to_string()
    }
}

fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

fn first_pair_with_product(target: u32) -> Option<(u32, u32)> {
    let mut found = None;
    'outer: for i in 1..10 {
        for j in i..10 {
            if i * j == target {
                found = Some((i, j));
                break 'outer;
            }
        }
    }
    found
}

fn collatz_steps(mut n: u64) -> u32 {
    let mut steps = 0;
    loop {
        if n == 1 {
            break steps;
        }
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
}

fn sum_of_odds(limit: u32) -> u32 {
    let mut total = 0;
    for i in 0..limit {
        if i % 2 == 0 {
            continue;
        }
        total += i;
    }
    total
}

fn main() {
    for n in 1..=15 {
        print!("{} ", fizzbuzz(n));
    }
    println!();
    println!("1부터 100까지 합: {}", sum_to(100));
    let primes: Vec<u32> = (1..30).filter(|&n| is_prime(n)).collect();
    println!("소수: {primes:?}");
    println!("곱이 12인 첫 쌍: {:?}", first_pair_with_product(12));
    println!("콜라츠 27: {}단계", collatz_steps(27));
    println!("10 미만 홀수의 합: {}", sum_of_odds(10));
    for n in (1..=3).rev() {
        println!("카운트다운 {n}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fizzbuzz_rules() {
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
        assert_eq!(fizzbuzz(7), "7");
    }

    #[test]
    fn sums() {
        assert_eq!(sum_to(100), 5050);
        assert_eq!(sum_to(0), 0);
    }

    #[test]
    fn primes() {
        assert!(is_prime(2));
        assert!(is_prime(29));
        assert!(!is_prime(1));
        assert!(!is_prime(21));
    }

    #[test]
    fn labeled_break() {
        assert_eq!(first_pair_with_product(12), Some((2, 6)));
        assert_eq!(first_pair_with_product(97), None);
    }

    #[test]
    fn loop_returns_value() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(27), 111);
    }

    #[test]
    fn continue_skips_evens() {
        assert_eq!(sum_of_odds(10), 25);
    }
}
```

## 배열 순회 비교

같은 합계를 `while`, `for`, 이터레이터로 구하면 다음과 같다.

```rust
fn sum_while(values: &[i32]) -> i32 {
    let mut i = 0;
    let mut total = 0;
    while i < values.len() {
        total += values[i];
        i += 1;
    }
    total
}

fn sum_for(values: &[i32]) -> i32 {
    let mut total = 0;
    for v in values {
        total += v;
    }
    total
}

fn sum_iter(values: &[i32]) -> i32 {
    values.iter().sum()
}

fn main() {
    let data = [1, 2, 3, 4];
    println!("{} {} {}", sum_while(&data), sum_for(&data), sum_iter(&data));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_versions_agree() {
        let data = [5, -2, 8];
        assert_eq!(sum_while(&data), 11);
        assert_eq!(sum_for(&data), 11);
        assert_eq!(sum_iter(&data), 11);
    }
}
```

일반적으로 `for`나 이터레이터가 가장 권장된다.

## 자주 하는 실수

- 조건에 정수를 써서 컴파일 오류가 난다.
- `if`/`else` 분기의 타입이 달라 `mismatched types`가 난다.
- `while` 안에서 증가 코드를 빼먹어 무한 루프가 된다.
- `a..b`의 끝이 미포함임을 잊어 off-by-one 오류를 만든다.
- 부호 없는 변수를 0에서 빼서 패닉이 난다(`while n >= 0` with `u32`는 항상 참).

## PowerShell에서 테스트

```powershell
$dir = Join-Path $env:TEMP "rust-control-flow"
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Location $dir
# main.rs 에 예제를 저장한 뒤
rustc --edition=2024 main.rs
.\main.exe
rustc --edition=2024 --test main.rs
.\main.exe
```

## 참고 자료

- [The Book: 제어 흐름](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
- [Rust by Example: 흐름 제어](https://doc.rust-lang.org/rust-by-example/flow_control.html)
- [std::ops::Range](https://doc.rust-lang.org/std/ops/struct.Range.html)
- [Rust Reference: 반복 표현식](https://doc.rust-lang.org/reference/expressions/loop-expr.html)
