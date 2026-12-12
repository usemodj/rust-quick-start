# Hello, World!

모든 프로그래밍 학습은 화면에 인사말을 출력하는 프로그램에서 시작한다. 이 장에서는 첫 Rust 프로그램을 작성하고 `rustc`로 직접 컴파일해 실행한 뒤, `main` 함수와 `println!` 매크로의 구조를 하나씩 뜯어 본다. Cargo는 다음 장에서 다루므로 여기서는 컴파일러만 사용해 "소스 → 실행 파일" 과정을 분명히 이해한다.

## 첫 프로그램 작성

작업 폴더를 만들고 `main.rs` 파일을 만든다. Rust 소스 파일 확장자는 `.rs`이며, 파일 이름은 관례상 소문자와 밑줄(`snake_case`)을 쓴다.

```powershell
mkdir hello_world
cd hello_world
notepad main.rs
```

파일 내용은 다음과 같다.

```rust
fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_runs() {
        assert_eq!(2 + 2, 4);
    }
}
```

`#[cfg(test)]` 모듈은 `--test`로 컴파일할 때만 포함되므로 일반 실행 결과에는 영향이 없다. 테스트 이야기는 18장에서 자세히 한다.

## rustc로 컴파일하고 실행

```powershell
rustc --edition=2024 main.rs
.\main.exe
```

출력은 `Hello, world!`이다. Windows에서는 `main.exe`와 함께 디버그 정보 파일 `main.pdb`가 만들어진다. macOS/Linux에서는 확장자 없는 `main` 파일이 생기며 `./main`으로 실행한다.

### 컴파일과 실행은 별개 단계

- Rust는 **사전 컴파일(ahead-of-time)** 언어다. 한 번 컴파일하면 Rust가 설치되지 않은 컴퓨터에서도 실행 파일을 실행할 수 있다.
- 소스 파일을 수정하면 반드시 다시 컴파일해야 한다. 흔한 실수는 수정만 하고 이전 실행 파일을 다시 실행하는 것이다.
- `--edition=2024`를 생략하면 가장 오래된 2015 에디션으로 컴파일되어 최신 문법이 오류가 될 수 있다.

## main 함수 살펴보기

```rust,ignore
fn main() {
}
```

- `fn`은 함수를 선언하는 키워드다.
- `main`은 프로그램이 시작될 때 가장 먼저 호출되는 **진입점**이다. 실행 파일에는 반드시 있어야 한다.
- `()`는 매개변수 목록이다. `main`은 인자를 받지 않는다. 명령줄 인자는 `std::env::args()`로 읽는다.
- `{ }`는 함수 본문이다. Rust는 중괄호 위치에 엄격하지 않지만 `rustfmt` 스타일(같은 줄에 여는 중괄호)을 따르는 것이 좋다.
- 들여쓰기는 공백 4칸이 표준이다.

`main`은 `Result`를 반환할 수도 있다. 이때 `Err`가 반환되면 프로그램은 0이 아닌 종료 코드로 끝난다.

## println! 매크로 살펴보기

```rust,ignore
println!("Hello, world!");
```

- 이름 끝의 `!`는 **매크로 호출**임을 뜻한다. 함수와 달리 매크로는 컴파일 시점에 코드로 확장되며, 인자 개수가 가변적일 수 있다.
- `println!`은 문자열 뒤에 줄바꿈을 붙여 표준 출력에 쓴다. 줄바꿈이 필요 없으면 `print!`를 쓴다.
- 문장 끝의 세미콜론 `;`은 문(statement)을 끝낸다. 빼먹으면 흔히 컴파일 오류가 난다.
- 문자열 리터럴은 UTF-8이므로 한글과 이모지를 그대로 쓸 수 있다.

### 포맷 지정자

| 형식 | 의미 | 예 |
| --- | --- | --- |
| `{}` | Display 출력 | `println!("{}", 5)` |
| `{:?}` | Debug 출력 | `println!("{:?}", "a")` |
| `{name}` | 변수 이름 직접 삽입 | `println!("{x}")` |
| `{:>5}` | 오른쪽 정렬, 너비 5 | `"    7"` |
| `{:.2}` | 소수점 2자리 | `3.14` |
| `{{` `}}` | 중괄호 문자 자체 | `{` `}` |

## 완전한 예제

인사말을 만드는 로직을 함수로 분리하면 테스트할 수 있다. 출력 자체보다 문자열을 만드는 함수를 테스트하는 것이 Rust의 일반적인 방식이다.

```rust
fn greeting(name: &str) -> String {
    if name.is_empty() {
        String::from("Hello, world!")
    } else {
        format!("Hello, {name}!")
    }
}

fn main() {
    println!("{}", greeting(""));
    println!("{}", greeting("Rust"));
    println!("안녕하세요, {}!", "러스트");
    print!("줄바꿈 없이 ");
    print!("이어서 출력");
    println!();
    println!("중괄호 출력: {{}}");
    eprintln!("이 줄은 표준 오류(stderr)로 나간다");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_greeting() {
        assert_eq!(greeting(""), "Hello, world!");
    }

    #[test]
    fn named_greeting() {
        assert_eq!(greeting("Rust"), "Hello, Rust!");
    }
}
```

`eprintln!`은 표준 오류 스트림에 쓴다. 출력을 파일로 리디렉션해도 오류 메시지는 터미널에 남는다.

## 자주 만나는 오류

다음은 세미콜론이나 매크로의 `!`를 빼먹는 경우로, 컴파일되지 않는다.

```rust,ignore
fn main() {
    println("Hello");      // 오류: println은 함수가 아니라 매크로이므로 ! 필요
    let x = 5              // 오류: 세미콜론 누락
}
```

- `cannot find function println`: `!`를 빼먹었다.
- `expected ;`: 세미콜론을 빼먹었다.
- 한글이 깨져 보이면 PowerShell 출력 인코딩 문제일 수 있다. `[Console]::OutputEncoding = [Text.Encoding]::UTF8`로 설정한다.

## 매크로와 함수 비교

| 구분 | 함수 | 매크로 |
| --- | --- | --- |
| 호출 | `foo()` | `foo!()` |
| 인자 수 | 고정 | 가변 가능 |
| 처리 시점 | 실행 시 | 컴파일 시 코드 확장 |
| 예 | `String::from` | `println!`, `format!`, `vec!` |

## PowerShell에서 테스트

```powershell
$dir = Join-Path $env:TEMP "rust-hello"
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Location $dir
# main.rs 에 위 예제를 저장한 뒤
rustc --edition=2024 main.rs
.\main.exe
rustc --edition=2024 --test main.rs
.\main.exe
```

## 참고 자료

- [The Book: Hello, World!](https://doc.rust-lang.org/book/ch01-02-hello-world.html)
- [Rust by Example: Hello World](https://doc.rust-lang.org/rust-by-example/hello.html)
- [std::fmt 포맷 문법](https://doc.rust-lang.org/std/fmt/)
- [println! 매크로 문서](https://doc.rust-lang.org/std/macro.println.html)
