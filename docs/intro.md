# Rust 소개

Rust는 Mozilla의 그레이던 호어(Graydon Hoare)가 시작해 현재는 Rust 재단과 커뮤니티가 이끄는 시스템 프로그래밍 언어다. C/C++처럼 하드웨어에 가깝고 빠르면서도, 컴파일 시점에 메모리 오류와 데이터 경합을 잡아 내는 것이 가장 큰 특징이다. 이 장에서는 Rust가 무엇이며 어디에 쓰이는지, 어떤 장점이 있는지, 그리고 이 튜토리얼을 어떻게 따라가면 좋은지 살펴본다.

## Rust란 무엇인가

Rust는 **컴파일 언어**이자 **정적 타입 언어**다. 소스 코드를 `rustc` 컴파일러가 기계어로 바꾸어 실행 파일을 만들며, 모든 값의 타입이 컴파일 시점에 정해진다. 가비지 컬렉터(GC)가 없고 별도의 런타임도 거의 필요 없다.

Rust가 해결하려는 문제는 다음과 같다.

- 시스템 언어는 빠르지만 널 포인터 역참조, 해제 후 사용(use-after-free), 버퍼 오버플로 같은 메모리 오류가 흔하다.
- 관리형 언어(GC 언어)는 안전하지만 실행 시간 비용과 예측하기 어려운 정지가 따른다.
- Rust는 **소유권(ownership)** 시스템으로 GC 없이도 메모리 안전성을 보장한다.

### 어디에 쓰이는가

| 분야 | 예시 |
| --- | --- |
| 시스템·운영체제 | 커널 모듈, 드라이버, 임베디드 펌웨어 |
| 명령줄 도구 | ripgrep, fd, bat 같은 빠른 CLI |
| 웹 서버·네트워크 | axum, actix-web, 프록시, 데이터베이스 엔진 |
| WebAssembly | 브라우저에서 실행되는 고성능 모듈 |
| 게임·그래픽 | Bevy 엔진, 도구 체인 |
| 클라우드·인프라 | 컨테이너 런타임, 서버리스 플랫폼 |

## Rust의 특징

### 안전성

Rust 컴파일러는 **빌림 검사기(borrow checker)** 로 참조의 유효성을 검증한다. 안전한 Rust(safe Rust)에서는 해제된 메모리 접근, 이중 해제, 데이터 경합이 컴파일 오류가 된다. 널(null) 대신 `Option<T>`를, 예외 대신 `Result<T, E>`를 써서 "값이 없을 수 있음"과 "실패할 수 있음"이 타입에 드러난다.

### 성능

- **제로 비용 추상화**: 반복자, 제네릭 같은 고수준 기능이 직접 짠 반복문 수준의 기계어로 컴파일된다.
- GC가 없어 지연 시간이 일정하고, 메모리 배치를 직접 제어할 수 있다.
- LLVM 백엔드를 사용해 강력한 최적화를 받는다.

### 동시성

소유권과 타입 시스템은 스레드 사이의 데이터 경합도 컴파일 시점에 막는다. 이를 "겁 없는 동시성(fearless concurrency)"이라고 부른다. 스레드 사이에 안전하지 않은 공유를 시도하면 프로그램이 실행되기 전에 오류가 난다.

### 생태계와 도구

- **Cargo**: 빌드, 테스트, 의존성 관리를 하나로 묶은 도구
- **crates.io**: 공개 패키지 저장소
- **rustfmt / clippy**: 자동 포맷터와 린터
- **rust-analyzer**: 편집기용 언어 서버
- 에러 메시지가 친절하고 원인과 해결책을 함께 보여 주는 것으로 유명하다.

## 다른 언어와 비교

| 항목 | Rust | C/C++ | Go | Python |
| --- | --- | --- | --- | --- |
| 메모리 관리 | 소유권 (컴파일 시점) | 수동 | GC | GC |
| 메모리 안전성 | 안전한 코드에서 보장 | 개발자 책임 | 보장 | 보장 |
| 실행 속도 | 매우 빠름 | 매우 빠름 | 빠름 | 느림 |
| 학습 곡선 | 가파름 | 가파름 | 완만 | 완만 |

Rust의 학습 곡선이 가파르다는 말은 사실이다. 처음에는 컴파일러가 코드를 자주 거부하지만, 그 거부 대부분이 실제 버그를 미리 잡아 준 것이다. "컴파일만 되면 대체로 잘 동작한다"는 경험이 Rust의 큰 매력이다.

## 이 튜토리얼의 구성과 학습 방법

튜토리얼은 여섯 부분과 부록으로 나뉜다.

- **1부 시작하기**: 소개, 설치, Hello World, Cargo
- **2부 프로그래밍 기본 개념**: 변수, 타입, 함수, 제어 흐름, 입출력
- **3부 핵심 개념**: 소유권, 참조, 구조체, 열거형, 모듈, 컬렉션, 오류 처리
- **4부 더 깊이**: 제네릭, 트레이트, 라이프타임, 클로저, 스마트 포인터, 테스트
- **5부 동시성과 실전**: 스레드, 비동기, 크레이트, 프로젝트
- **6부 고급 기능**: 안전하지 않은 Rust(unsafe), 매크로

### 학습 방법

- 코드를 눈으로만 읽지 말고 **직접 입력하고 실행**한다.
- 컴파일러 오류를 두려워하지 말고 메시지를 끝까지 읽는다.
- 예제마다 포함된 `#[cfg(test)]` 테스트를 실행해 동작을 확인하고, 값을 바꿔 보며 실험한다.
- 막히면 공식 문서 The Rust Programming Language(일명 "The Book")를 함께 본다.

## 완전한 예제

Rust 프로그램이 어떻게 생겼는지 맛보기로 확인해 보자. 아직 모든 문법을 이해할 필요는 없다. 안전성(`Option`), 성능(반복자), 테스트가 한 파일에 들어 있다는 점만 보면 된다.

```rust
fn largest(values: &[i32]) -> Option<i32> {
    values.iter().copied().max()
}

fn average(values: &[i32]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        let sum: i32 = values.iter().sum();
        Some(sum as f64 / values.len() as f64)
    }
}

fn main() {
    let numbers = [3, 9, 4, 1];
    match largest(&numbers) {
        Some(max) => println!("가장 큰 값: {max}"),
        None => println!("값이 없습니다"),
    }
    if let Some(avg) = average(&numbers) {
        println!("평균: {avg:.2}");
    }
    println!("빈 배열의 최댓값: {:?}", largest(&[]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_largest() {
        assert_eq!(largest(&[3, 9, 4, 1]), Some(9));
    }

    #[test]
    fn empty_slice_has_no_largest() {
        assert_eq!(largest(&[]), None);
        assert_eq!(average(&[]), None);
    }

    #[test]
    fn computes_average() {
        assert_eq!(average(&[2, 4]), Some(3.0));
    }
}
```

빈 배열에서 최댓값을 구하면 다른 언어에서는 예외나 널이 나오기 쉽지만, Rust에서는 `None`이라는 값으로 표현되고 컴파일러가 처리를 강제한다.

## 컴파일러가 잡아 주는 오류 예

다음 코드는 의도적으로 컴파일되지 않는다. 이동(move)된 값을 다시 쓰려 하기 때문이다. 소유권은 10장에서 자세히 다룬다.

```rust,ignore
fn main() {
    let s = String::from("hello");
    let t = s;
    println!("{s}"); // 오류: s의 소유권은 t로 이동했다
    println!("{t}");
}
```

다른 언어라면 실행 중에 문제가 되었을 코드가 Rust에서는 빌드 단계에서 차단된다.

## 자주 하는 오해

- "Rust는 어려워서 실무에 못 쓴다" → 대규모 서비스와 운영체제 프로젝트에서 실제로 쓰인다.
- "unsafe가 있으니 안전하지 않다" → `unsafe`는 좁은 범위에 격리되며, 안전한 코드는 그 위에서 안전성을 보장하도록 설계된다.
- "빌림 검사기와 싸운다" → 처음에는 그렇지만, 규칙이 몸에 익으면 설계가 오히려 단순해진다.

## PowerShell에서 테스트

```powershell
$dir = Join-Path $env:TEMP "rust-intro"
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Location $dir
# main.rs 에 위 예제를 저장한 뒤
rustc --edition=2024 main.rs
.\main.exe
rustc --edition=2024 --test main.rs
.\main.exe
```

## 참고 자료

- [The Rust Programming Language (한국어판 포함)](https://doc.rust-lang.org/book/)
- [Rust 공식 웹사이트](https://www.rust-lang.org/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [표준 라이브러리 문서](https://doc.rust-lang.org/std/)
- [Rust 학습 페이지](https://www.rust-lang.org/learn)
