# 변수와 가변성

Rust에서 변수는 기본적으로 **불변(immutable)** 이다. 한 번 값을 묶으면 바꿀 수 없고, 바꾸려면 `mut`를 명시해야 한다. 이는 "값이 언제 어디서 바뀌는지"를 코드만 보고 추론하게 해 주며, 버그와 데이터 경합을 줄이는 Rust의 기본 철학이다. 이 장에서는 `let`, `mut`, 상수 `const`, 정적 변수 `static`, 섀도잉을 다룬다.

## let과 불변성

```rust,ignore
let x = 5;
x = 6; // 오류: 불변 변수에 두 번 대입할 수 없다
```

`let`으로 선언한 변수는 값을 바꿀 수 없다. 컴파일러 메시지는 `cannot assign twice to immutable variable`이다.

불변이 기본인 이유는 다음과 같다.

- 값이 바뀌지 않으면 코드를 읽을 때 추적할 상태가 줄어든다.
- 여러 곳에서 값을 공유해도 안전하다(특히 동시성).
- 컴파일러가 더 적극적으로 최적화할 수 있다.

변수의 타입을 직접 쓰고 싶으면 `let x: i32 = 5;`처럼 콜론 뒤에 적는다. 초기화 없이 선언할 수도 있지만, 사용하기 전에 모든 경로에서 값이 정해져야 한다.

## mut로 가변 변수 만들기

```rust,ignore
let mut count = 0;
count += 1;
```

`mut`를 붙이면 같은 타입의 새 값을 대입할 수 있다. 다만 **타입은 바꿀 수 없다**. `let mut s = "abc"; s = 5;`는 오류다.

### 주의점

- 필요한 곳에만 `mut`를 쓴다. 쓰지 않는 `mut`는 컴파일러가 경고(`unused_mut`)한다.
- 큰 데이터 구조는 복사하는 대신 제자리에서 수정하는 것이 효율적일 때 `mut`가 유용하다.
- 함수에 가변 참조를 넘길 때는 `&mut`가 필요하다(11장).

## 상수 const

```rust,ignore
const MAX_POINTS: u32 = 100_000;
```

| 구분 | `let` | `const` |
| --- | --- | --- |
| 가변 가능 | `mut`로 가능 | 불가능 |
| 타입 표기 | 생략 가능 | **필수** |
| 값 | 실행 시 계산 가능 | 컴파일 시 계산되는 상수 식만 |
| 범위 | 블록 | 전역을 포함해 어디서나 선언 가능 |
| 이름 규칙 | `snake_case` | `SCREAMING_SNAKE_CASE` |

숫자 리터럴의 밑줄(`100_000`)은 가독성을 위한 구분자일 뿐이다. 프로그램 전체에서 쓰는 설정값, 수학 상수, 제한값은 `const`로 정의하고 이름을 붙인다. "매직 넘버" 대신 이름 있는 상수를 쓰면 의미가 분명해진다.

## 정적 변수 static

```rust,ignore
static GREETING: &str = "안녕하세요";
```

- `static`은 프로그램 전체 수명(`'static`)을 가지는 **메모리 위치가 하나 고정된** 값이다.
- `const`는 사용되는 곳마다 값이 인라인되지만 `static`은 주소가 하나다.
- 가변 정적 변수 `static mut`는 접근에 `unsafe`가 필요하고 데이터 경합 위험이 있으므로 피한다. 전역 상태가 필요하면 `AtomicUsize`, `Mutex`, `OnceLock` 같은 안전한 도구를 쓴다.

일반적으로는 `const`를 먼저 고려하고, 주소가 고정되어야 하거나 큰 데이터를 하나만 두어야 할 때 `static`을 쓴다.

## 섀도잉

같은 이름으로 `let`을 다시 쓰면 이전 변수를 **가린다**(shadowing).

```rust,ignore
let x = 5;
let x = x + 1;      // 6, 새로운 변수
{
    let x = x * 2;  // 12, 이 블록 안에서만
}
// 여기서 x 는 다시 6
```

### 섀도잉과 mut의 차이

| 항목 | `mut` | 섀도잉 |
| --- | --- | --- |
| 새 변수인가 | 같은 변수 | 새 변수 |
| 타입 변경 | 불가 | 가능 |
| 변환 후 다시 불변 | 아니오 | 예 |

```rust,ignore
let spaces = "   ";
let spaces = spaces.len(); // &str 에서 usize 로 타입이 바뀜
```

문자열을 숫자로 파싱할 때 같은 이름을 다시 쓰는 용도로 자주 쓴다. 단, 지나치게 쓰면 어떤 값을 가리키는지 혼란스러우므로 의미가 달라지면 이름도 바꾸는 편이 낫다.

## 변수의 범위(scope)

변수는 선언된 블록 `{ }`이 끝나면 사라진다. 안쪽 블록에서 바깥 변수를 쓸 수 있지만 반대는 안 된다. 블록 자체도 식이므로 값을 낼 수 있다.

```rust,ignore
let y = {
    let a = 3;
    a + 1 // 세미콜론 없음 → 블록의 값
};
```

## 완전한 예제

불변, 가변, 상수, 섀도잉을 모두 사용하는 프로그램이다.

```rust
const TAX_PERCENT: u32 = 10;
static CURRENCY: &str = "원";

fn with_tax(price: u32) -> u32 {
    price + price * TAX_PERCENT / 100
}

fn running_total(prices: &[u32]) -> u32 {
    let mut total = 0;
    for price in prices {
        total += with_tax(*price);
    }
    total
}

fn parse_or_zero(text: &str) -> u32 {
    let text = text.trim();       // 섀도잉: &str -> &str
    let text: u32 = text.parse().unwrap_or(0); // 섀도잉: &str -> u32
    text
}

fn main() {
    let prices = [1000, 2500, 400];
    let total = running_total(&prices);
    println!("합계(세금 포함): {total}{CURRENCY}");

    let input = " 1200 ";
    let value = parse_or_zero(input);
    println!("파싱한 값: {value}");

    let x = 5;
    let x = x + 1;
    {
        let x = x * 2;
        println!("안쪽 x = {x}");
    }
    println!("바깥 x = {x}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tax_is_added() {
        assert_eq!(with_tax(1000), 1100);
    }

    #[test]
    fn totals_prices() {
        assert_eq!(running_total(&[1000, 2500, 400]), 1100 + 2750 + 440);
        assert_eq!(running_total(&[]), 0);
    }

    #[test]
    fn parse_falls_back_to_zero() {
        assert_eq!(parse_or_zero(" 42 "), 42);
        assert_eq!(parse_or_zero("abc"), 0);
    }
}
```

## 가변성 활용 예제

가변 변수로 값을 누적하고 `const`로 한계를 두는 또 다른 예다. 피보나치 수열을 만든다.

```rust
const LIMIT: usize = 10;

fn fibonacci(count: usize) -> Vec<u64> {
    let mut result = Vec::with_capacity(count);
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..count {
        result.push(a);
        (a, b) = (b, a + b);
    }
    result
}

fn main() {
    let numbers = fibonacci(LIMIT);
    println!("{numbers:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_numbers() {
        assert_eq!(fibonacci(7), vec![0, 1, 1, 2, 3, 5, 8]);
    }

    #[test]
    fn zero_count_is_empty() {
        assert!(fibonacci(0).is_empty());
    }
}
```

## 자주 하는 실수

- `mut`를 붙이지 않고 값을 바꾸려다 컴파일 오류가 난다. 메시지가 `help: consider making this binding mutable`을 제안한다.
- `const`에 타입을 빼먹는다.
- 섀도잉으로 의도치 않게 값을 가려 버그를 만든다.
- `static mut`를 안이한 전역 변수처럼 쓴다.

## PowerShell에서 테스트

```powershell
$dir = Join-Path $env:TEMP "rust-variables"
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Location $dir
# main.rs 에 예제를 저장한 뒤
rustc --edition=2024 main.rs
.\main.exe
rustc --edition=2024 --test main.rs
.\main.exe
```

## 참고 자료

- [The Book: 변수와 가변성](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
- [Rust by Example: 변수 바인딩](https://doc.rust-lang.org/rust-by-example/variable_bindings.html)
- [Rust by Example: const와 static](https://doc.rust-lang.org/rust-by-example/custom_types/constants.html)
- [표준 라이브러리: OnceLock](https://doc.rust-lang.org/std/sync/struct.OnceLock.html)
