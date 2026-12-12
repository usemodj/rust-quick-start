# 안전하지 않은 Rust (unsafe)

Rust 컴파일러는 메모리 안전성을 보장하지만, 모든 올바른 프로그램을 증명할 수는 없습니다. 운영체제 호출, 하드웨어 접근, C 라이브러리 연동, 극한의 성능 최적화처럼 컴파일러가 검증할 수 없는 일을 하려면 `unsafe`가 필요합니다. 이 장은 `unsafe`가 무엇을 허용하고 무엇을 허용하지 않는지, 그리고 안전하게 감싸는 방법을 다룹니다. `Send`와 `Sync`, 스레드 예제가 나오므로 [25장 동시성](/docs/concurrency)을 먼저 읽는 것이 좋습니다.

1. `unsafe`의 의미
2. 원시 포인터
3. unsafe 함수와 안전한 추상화
4. `extern`으로 C 함수 호출과 노출
5. 가변 정적 변수
6. unsafe 트레이트: `Send`, `Sync`
7. 유니온
8. 흔한 정의되지 않은 동작(UB)
9. 안전한 래퍼 작성 요령과 Miri
10. 흔한 컴파일 에러

## unsafe의 의미

`unsafe`는 "검사를 끈다"가 아니라 **"이 부분의 안전은 컴파일러 대신 내가 보장한다"** 는 약속입니다. 빌림 검사기는 `unsafe` 블록 안에서도 그대로 동작합니다. 대신 다음 다섯 가지 **슈퍼파워**가 추가로 허용됩니다.

| 슈퍼파워 | 설명 |
| --- | --- |
| 원시 포인터 역참조 | `*const T`, `*mut T`가 가리키는 값 읽기·쓰기 |
| unsafe 함수·메서드 호출 | 호출자가 조건을 지켜야 하는 함수 |
| 가변 정적 변수 접근 | `static mut` 읽기·쓰기 |
| unsafe 트레이트 구현 | `unsafe impl Send for ...` |
| 유니온 필드 읽기 | 어떤 필드가 유효한지 컴파일러가 모름 |

규칙은 단순합니다. **unsafe 블록은 가능한 한 작게** 만들고, 그 위에 **안전한 인터페이스**를 얹습니다. 버그가 났을 때 의심할 범위가 `unsafe` 블록과 그 불변식으로 좁혀지기 때문입니다.

## 원시 포인터

원시 포인터는 참조와 달리 널일 수 있고, 유효성·정렬·별칭 규칙이 검사되지 않습니다. **만드는 것은 안전**하고 **역참조가 unsafe**입니다.

```rust
fn main() {
    let mut num = 5;

    let r1 = &num as *const i32;     // 불변 원시 포인터
    let r2 = &mut num as *mut i32;   // 가변 원시 포인터

    unsafe {
        *r2 += 1;
        println!("r1 = {}", *r1);
        println!("r2 = {}", *r2);
    }

    let null: *const i32 = std::ptr::null();
    println!("널인가? {}", null.is_null());
}
```

`r1`과 `r2`는 같은 값을 가리키는 불변·가변 포인터가 동시에 존재합니다. 참조였다면 컴파일 에러지만 포인터는 허용됩니다. 대신 데이터 경쟁과 별칭 규칙 위반은 개발자 책임입니다.

### 임의 주소와 포인터 연산

```rust
fn main() {
    let v = [10, 20, 30, 40];
    let p = v.as_ptr();

    unsafe {
        println!("{}", *p.add(2));        // 30
        println!("{}", p.add(3).read());  // 40
    }
}
```

`add`, `offset`은 결과가 같은 할당 객체 안(또는 바로 끝)이어야 합니다. 벗어나면 만드는 순간부터 UB입니다.

## unsafe 함수와 안전한 추상화

`unsafe fn`은 호출자가 지켜야 할 조건(안전 계약)이 있는 함수입니다. 문서에 `# Safety` 절로 조건을 적는 것이 관례입니다.

```rust
/// # Safety
/// `ptr`은 유효하고 정렬된 `i32`를 가리켜야 합니다.
unsafe fn read_i32(ptr: *const i32) -> i32 {
    unsafe { *ptr }
}

fn main() {
    let x = 42;
    let v = unsafe { read_i32(&x) };
    println!("{v}");
}
```

Rust 2024 에디션에서는 `unsafe fn` 본문 안에서도 unsafe 연산을 별도 `unsafe {}` 블록으로 감싸야 합니다(`unsafe_op_in_unsafe_fn` 린트).

### 안전한 추상화 만들기: split_at_mut

표준 라이브러리의 `split_at_mut`은 슬라이스를 겹치지 않는 두 가변 슬라이스로 나눕니다. 안전한 코드만으로는 구현할 수 없습니다(같은 슬라이스를 두 번 가변 빌림하기 때문).

```rust
use std::slice;

fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();

    assert!(mid <= len); // 안전 계약을 직접 검사

    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let (a, b) = split_at_mut(&mut v, 3);
    a[0] = 100;
    b[0] = 400;
    println!("{a:?} {b:?}");
}
```

두 슬라이스가 겹치지 않고 범위가 유효하다는 것을 `assert!`가 보장하므로, 이 함수는 **안전한 함수(`fn`)** 로 공개해도 됩니다. 이것이 unsafe를 쓰는 올바른 방식입니다. 내부는 unsafe, 외부는 안전.

### 잘못된 예: 안전하지 않은 함수를 안전한 척 공개

```rust,ignore
// 나쁜 예: mid 검사가 없다. 안전한 fn으로 공개하면 안 됨
fn bad_split(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid), // mid > len이면 언더플로
        )
    }
}
```

`mid`가 크면 범위 밖 메모리를 슬라이스로 만들게 되어 안전한 코드만 써도 UB가 일어납니다. 이런 함수는 `unsafe fn`으로 표시하거나 검사를 추가해야 합니다.

## extern으로 C 함수 호출과 노출

### C 함수 호출 (FFI)

외부 함수는 컴파일러가 검증할 수 없으므로 호출은 항상 unsafe입니다. Rust 2024에서는 `extern` 블록에 `unsafe`를 붙입니다.

```rust
unsafe extern "C" {
    fn abs(input: i32) -> i32;
    fn strlen(s: *const std::ffi::c_char) -> usize;
}

fn main() {
    unsafe {
        println!("{}", abs(-3));
        let s = std::ffi::CString::new("hello").unwrap();
        println!("{}", strlen(s.as_ptr()));
    }
}
```

C 문자열은 널 종료이므로 `CString`/`CStr`을 씁니다. 안전한 래퍼로 감싸 두면 호출부에서 unsafe가 사라집니다.

```rust
unsafe extern "C" {
    safe fn abs(input: i32) -> i32; // 2024: 안전하다고 직접 선언
}

fn main() {
    println!("{}", abs(-9));
}
```

### Rust 함수를 C에 노출

```rust
#[unsafe(no_mangle)]
pub extern "C" fn add_from_rust(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", add_from_rust(1, 2));
}
```

`no_mangle`은 심벌 이름을 바꾸지 않게 하며 2024 에디션에서는 `#[unsafe(no_mangle)]`로 씁니다. 라이브러리로 내보내려면 `Cargo.toml`에 `crate-type = ["cdylib"]`를 지정합니다. FFI 경계에서는 `#[repr(C)]` 구조체를 쓰고, 패닉이 C로 넘어가지 않게 주의합니다.

```rust
#[repr(C)]
struct Point {
    x: f64,
    y: f64,
}

fn main() {
    println!("{}", std::mem::size_of::<Point>()); // 16, C와 같은 배치
}
```

## 가변 정적 변수

`static mut`은 전역 가변 상태이며 접근이 모두 unsafe입니다. 여러 스레드에서 접근하면 데이터 경쟁이 됩니다.

```rust
static mut COUNTER: u32 = 0;

fn add(n: u32) {
    unsafe {
        COUNTER += n; // 2024에서는 참조를 만드는 접근이 deny 린트
    }
}

fn main() {
    add(3);
    let v = unsafe { COUNTER };
    println!("{v}");
}
```

Rust 2024 에디션은 `static mut`에 대한 참조 생성(`&COUNTER`)을 거부합니다(`static_mut_refs`). **가능하면 `static mut`을 쓰지 말고** 안전한 대안을 쓰세요.

```rust
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

static COUNTER: AtomicU32 = AtomicU32::new(0);
static NAMES: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn main() {
    COUNTER.fetch_add(3, Ordering::Relaxed);
    NAMES.lock().unwrap().push("rust".to_string());
    println!("{} {:?}", COUNTER.load(Ordering::Relaxed), NAMES.lock().unwrap());
}
```

## unsafe 트레이트: Send, Sync

트레이트의 불변식을 컴파일러가 확인할 수 없을 때 `unsafe trait`로 선언하고, 구현할 때 `unsafe impl`을 씁니다. 대표적인 것이 `Send`(스레드 간 이동 가능)와 `Sync`(스레드 간 공유 가능)입니다. 원시 포인터를 담은 타입은 자동으로 둘 다 구현되지 않습니다.

```rust
use std::thread;

struct Wrapper(*mut i32);

// 우리가 이 포인터를 한 번에 한 스레드만 쓴다고 보장할 때만 사용
unsafe impl Send for Wrapper {}

fn main() {
    let mut value = 10;
    let w = Wrapper(&mut value as *mut i32);

    thread::scope(|s| {
        s.spawn(move || {
            let w = w;
            unsafe { *w.0 += 1 };
        });
    });
    println!("{value}");
}
```

`unsafe impl Send`는 잘못 쓰면 데이터 경쟁으로 직결됩니다. 가능하면 `Arc<Mutex<T>>`를 쓰고, 정말 필요할 때만 구현하며 근거를 주석으로 남깁니다. 직접 `unsafe trait`를 만드는 경우는 드뭅니다.

```rust
unsafe trait Zeroable {} // 모든 비트가 0인 값이 유효함을 구현자가 보장

unsafe impl Zeroable for u32 {}
unsafe impl Zeroable for f64 {}

fn zeroed<T: Zeroable>() -> T {
    unsafe { std::mem::zeroed() }
}

fn main() {
    let a: u32 = zeroed();
    let b: f64 = zeroed();
    println!("{a} {b}");
}
```

## 유니온

`union`은 같은 메모리를 여러 타입으로 해석합니다. 주로 C와의 상호 운용에 쓰이며 필드 읽기는 unsafe입니다.

```rust
#[repr(C)]
union IntOrFloat {
    i: u32,
    f: f32,
}

fn main() {
    let u = IntOrFloat { f: 1.0 };
    let bits = unsafe { u.i };
    println!("{bits:#x}"); // 0x3f800000
}
```

같은 목적은 `f32::to_bits`로 안전하게 할 수 있습니다. 일반적인 Rust 코드는 유니온 대신 `enum`을 씁니다.

```rust
fn main() {
    println!("{:#x}", 1.0f32.to_bits());
}
```

## 흔한 정의되지 않은 동작

UB가 발생하면 프로그램은 어떻게 되든 상관없는 상태가 되며 컴파일러 최적화로 증상이 멀리서 나타납니다. 대표적인 원인은 다음과 같습니다.

| UB | 예 |
| --- | --- |
| 댕글링·널 포인터 역참조 | 해제된 `Vec`의 포인터를 읽음 |
| 정렬되지 않은 포인터 읽기 | `*const u32`가 홀수 주소 |
| 범위 밖 접근 | 슬라이스 길이를 넘는 `add` |
| 별칭 규칙 위반 | 같은 데이터에 `&mut`가 둘 |
| 잘못된 값 생성 | `bool`에 2, 널 `&T`, 유효하지 않은 `char`, 잘못된 enum 판별값 |
| 초기화되지 않은 메모리 읽기 | `MaybeUninit`을 초기화 없이 `assume_init` |
| 데이터 경쟁 | 동기화 없이 여러 스레드가 쓰기 |

```rust
fn main() {
    let p: *const i32;
    {
        let x = 5;
        p = &x;
    }
    // x는 이미 사라졌다. 아래를 실행하면 UB다.
    println!("{}", p.is_null()); // 읽지 않고 널 검사만: 안전
}
```

위 코드는 역참조를 하지 않아 안전합니다. 같은 `p`를 `unsafe { *p }`로 읽는 순간 UB입니다. 컴파일은 되지만 "가끔 맞는 값이 나온다"는 점이 UB의 위험함입니다.

### 초기화되지 않은 메모리: MaybeUninit

```rust
use std::mem::MaybeUninit;

fn main() {
    let mut slot = MaybeUninit::<u32>::uninit();
    slot.write(7);                       // 초기화한 뒤에만
    let v = unsafe { slot.assume_init() };
    println!("{v}");
}
```

`std::mem::uninitialized`나 `zeroed()`로 참조·`Box`를 만드는 것은 UB이므로 금지입니다. 초기화 전 메모리는 반드시 `MaybeUninit`에 둡니다.

### transmute는 마지막 수단

```rust
fn main() {
    let bytes: [u8; 4] = unsafe { std::mem::transmute(0x12345678u32) };
    println!("{bytes:?}");

    // 같은 일을 안전하게
    println!("{:?}", 0x12345678u32.to_ne_bytes());
}
```

`transmute`는 크기만 같으면 아무 타입으로나 바꾸므로 UB를 만들기 쉽습니다. `from_ne_bytes`, `to_bits`, `as` 같은 안전한 대안이 있으면 그것을 씁니다.

## 안전한 래퍼 작성 요령과 Miri

실전에서는 다음 순서로 접근합니다.

1. **안전한 코드로 먼저 시도**한다(`split_at_mut`, `Vec`, `Rc<RefCell>` 등 표준 API 활용).
2. unsafe가 꼭 필요하면 **작은 모듈**에 가둔다.
3. 타입의 **불변식**을 주석으로 적고, 생성자에서 검증하며, 필드는 비공개로 둔다.
4. `unsafe fn`에는 `# Safety` 문서를, 각 `unsafe {}` 블록에는 왜 안전한지 `// SAFETY:` 주석을 단다.
5. **테스트와 Miri**로 검증한다.

```rust
pub struct EvenNumber(u32);

impl EvenNumber {
    pub fn new(n: u32) -> Option<Self> {
        (n % 2 == 0).then_some(Self(n))
    }

    pub fn get(&self) -> u32 {
        self.0
    }

    /// # Safety
    /// `n`은 짝수여야 합니다.
    pub unsafe fn new_unchecked(n: u32) -> Self {
        debug_assert!(n % 2 == 0);
        Self(n)
    }
}

fn main() {
    let a = EvenNumber::new(4).unwrap();
    // SAFETY: 6은 짝수이다.
    let b = unsafe { EvenNumber::new_unchecked(6) };
    println!("{} {}", a.get(), b.get());
    println!("{}", EvenNumber::new(5).is_none());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_odd_numbers() {
        assert!(EvenNumber::new(5).is_none());
        assert_eq!(EvenNumber::new(8).unwrap().get(), 8);
    }
}
```

`_unchecked` 접미사는 "검증을 생략하는 unsafe 버전"을 뜻하는 표준 라이브러리 관례입니다(`get_unchecked`, `from_utf8_unchecked`).

### Miri

Miri는 MIR 인터프리터로, 테스트를 실행하며 UB(댕글링 접근, 정렬 위반, 초기화 안 된 읽기, 별칭 위반 등)를 잡아 줍니다. nightly 툴체인이 필요합니다.

```powershell
rustup +nightly component add miri
cargo +nightly miri test
```

실행이 느리고 FFI·일부 시스템 호출은 지원하지 않지만, unsafe 코드를 쓴다면 CI에 넣을 가치가 큽니다. `cargo clippy`의 `undocumented_unsafe_blocks` 린트를 켜면 `// SAFETY:` 주석 누락도 잡을 수 있습니다.

## 흔한 컴파일 에러

```rust,ignore
fn main() {
    let x = 5;
    let p = &x as *const i32;
    println!("{}", *p); // 컴파일 에러
}
```

```text
error[E0133]: dereference of raw pointer is unsafe and requires unsafe function or block
```

`unsafe {}` 블록으로 감싸고, 포인터가 유효한 이유를 확인합니다.

| 에러 | 원인 | 해결 |
| --- | --- | --- |
| E0133 unsafe 연산 | unsafe 블록 밖에서 역참조·unsafe 함수·`static mut` 사용 | `unsafe {}`로 감싸고 조건 확인 |
| E0277 `*mut T` cannot be sent between threads | 원시 포인터는 `Send`가 아님 | 래퍼에 `unsafe impl Send` 또는 `Arc<Mutex>` |
| `static_mut_refs` 오류(2024) | `static mut`의 참조 생성 | 원자 타입, `Mutex`, `OnceLock` 사용 |
| `missing unsafe` (2024) | `extern` 블록·`no_mangle`에 `unsafe` 누락 | `unsafe extern`, `#[unsafe(no_mangle)]` |
| E0512 transmute 크기 불일치 | 두 타입의 크기가 다름 | 크기를 맞추거나 안전한 변환 사용 |

팁:

- `unsafe`가 많다는 것은 설계를 다시 볼 신호입니다. 표준 라이브러리나 검증된 크레이트(`bytemuck`, `zerocopy` 등)로 대체할 수 있는지 먼저 확인합니다.
- 안전한 함수 안에 unsafe가 있다면 "어떤 입력에도 UB가 없다"를 스스로 증명할 수 있어야 합니다.
- 단위 테스트에는 경계값(빈 슬라이스, 길이와 같은 인덱스, 큰 값)을 포함합니다.

## 참고 자료

- [The Rust Book: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/)
- [Rust Reference: Unsafety](https://doc.rust-lang.org/reference/unsafety.html)
- [Miri](https://github.com/rust-lang/miri)
