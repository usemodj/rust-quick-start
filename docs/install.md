# Rust 설치

Rust는 공식 설치 관리자 `rustup`으로 설치한다. rustup은 컴파일러(`rustc`), 패키지 관리자(`cargo`), 표준 라이브러리 문서 등을 한 번에 설치하고, 이후 버전 업데이트와 여러 툴체인 전환까지 맡는다. 이 장에서는 운영체제별 설치 방법, 설치 확인, 툴체인 관리, 편집기 설정, 문제 해결을 다룬다.

## rustup으로 설치하기

### Windows

- 공식 사이트(https://rustup.rs)에서 `rustup-init.exe`를 내려받아 실행한다.
- Windows에서는 기본적으로 **MSVC 툴체인**을 사용하므로 Visual Studio Build Tools(C++ 빌드 도구)가 필요하다. 설치 프로그램이 없다고 안내하면 "Visual Studio Build Tools"에서 **C++를 사용한 데스크톱 개발** 워크로드를 설치한다.
- 설치 중 나오는 선택지에서 기본값(1번)을 선택하면 된다.
- winget을 쓴다면 다음 명령으로도 설치할 수 있다.

```powershell
winget install Rustlang.Rustup
```

### macOS와 Linux

터미널에서 다음 명령을 실행한다. 링커로 쓸 C 컴파일러(macOS는 Xcode Command Line Tools, Linux는 `build-essential` 등)가 필요하다.

```text
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 설치되는 위치

| 항목 | 위치 |
| --- | --- |
| 도구 모음 | `%USERPROFILE%\.cargo\bin` (Linux/macOS는 `~/.cargo/bin`) |
| 툴체인 | `%USERPROFILE%\.rustup` |

설치기가 `PATH`에 `.cargo\bin`을 추가한다. **이미 열려 있던 터미널은 PATH가 갱신되지 않으므로** 새 터미널을 열어야 한다는 점이 흔한 함정이다.

## 설치 확인

```powershell
rustc --version
cargo --version
rustup --version
```

출력은 대략 `rustc 1.xx.x (해시 날짜)` 형태다. 명령을 찾을 수 없다는 오류가 나오면 새 터미널을 열거나 PATH에 `.cargo\bin`이 있는지 확인한다.

```powershell
$env:PATH -split ';' | Select-String cargo
```

## 툴체인 관리

Rust는 세 가지 **릴리스 채널**을 제공한다.

| 채널 | 설명 | 주기 |
| --- | --- | --- |
| stable | 안정판. 일반적으로 사용 | 6주마다 |
| beta | 다음 stable 후보 | 6주마다 |
| nightly | 매일 빌드. 실험적 기능 사용 가능 | 매일 |

```powershell
rustup update                       # 설치된 툴체인 모두 업데이트
rustup toolchain install nightly    # nightly 추가 설치
rustup default stable               # 기본 툴체인 지정
rustup show                         # 현재 상태 확인
cargo +nightly build                # 한 번만 nightly로 빌드
rustup component add clippy rustfmt # 린터와 포맷터 추가
```

프로젝트 루트에 `rust-toolchain.toml` 파일을 두면 그 프로젝트에서 쓸 채널을 고정할 수 있다.

```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
```

### 에디션(edition)

Rust는 하위 호환을 깨지 않으면서 언어를 개선하기 위해 **에디션**을 둔다(2015, 2018, 2021, 2024). 이 튜토리얼은 2024 에디션을 사용하며, `rustc` 직접 호출 시 `--edition=2024`를 붙인다. Cargo 프로젝트에서는 `Cargo.toml`의 `edition` 값이 이를 결정한다.

## 편집기 설정

VS Code를 권장한다.

- 확장 **rust-analyzer**를 설치한다. 자동 완성, 타입 힌트, 정의 이동, 인라인 오류를 제공한다.
- 디버깅이 필요하면 **CodeLLDB** 또는 C/C++ 확장을 추가한다.
- 설정에서 저장 시 포맷(`editor.formatOnSave`)을 켜면 rustfmt가 자동 적용된다.
- `Cargo.toml`이 있는 폴더를 **작업 영역 루트**로 열어야 rust-analyzer가 프로젝트를 인식한다.

## 설치 문제 해결

| 증상 | 원인과 해결 |
| --- | --- |
| `linker 'link.exe' not found` | MSVC 빌드 도구가 없다. Visual Studio Build Tools의 C++ 워크로드를 설치한다. |
| `'rustc' is not recognized` | PATH가 갱신되지 않았다. 새 터미널을 연다. |
| 다운로드가 실패한다 | 회사 프록시 환경이면 `HTTPS_PROXY` 환경 변수를 설정한다. |
| 백신이 빌드를 느리게 한다 | `.cargo`와 프로젝트의 `target` 폴더를 검사 예외로 지정한다. |
| 디스크 용량이 부족하다 | `target` 폴더가 커질 수 있다. `cargo clean`으로 정리한다. |

제거는 `rustup self uninstall`로 한다.

## 완전한 예제

설치가 끝나면 컴파일러 버전 정보를 프로그램 안에서 확인할 수는 없지만, 빌드 시점에 정해지는 정보(에디션 영향을 받는 기능, 대상 운영체제 등)는 읽을 수 있다. 다음 예제는 `cfg!` 매크로와 `std::env::consts`로 실행 환경을 출력한다.

```rust
use std::env::consts::{ARCH, OS};

fn describe_platform() -> String {
    format!("{OS}/{ARCH}")
}

fn is_supported_os(os: &str) -> bool {
    matches!(os, "windows" | "macos" | "linux")
}

fn main() {
    println!("플랫폼: {}", describe_platform());
    println!("디버그 빌드인가: {}", cfg!(debug_assertions));
    println!("지원 OS인가: {}", is_supported_os(OS));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_contains_separator() {
        assert!(describe_platform().contains('/'));
    }

    #[test]
    fn recognizes_known_os() {
        assert!(is_supported_os("windows"));
        assert!(!is_supported_os("plan9"));
    }
}
```

## 설치 직후 점검 스크립트

설치 상태를 한 번에 확인하는 PowerShell 스크립트 예다.

```powershell
foreach ($tool in "rustc", "cargo", "rustup") {
    $cmd = Get-Command $tool -ErrorAction SilentlyContinue
    if ($cmd) { "{0}: {1}" -f $tool, (& $tool --version) }
    else { "{0}: 설치되지 않음" -f $tool }
}
```

## PowerShell에서 테스트

```powershell
$dir = Join-Path $env:TEMP "rust-install"
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Location $dir
# main.rs 에 위 예제를 저장한 뒤
rustc --edition=2024 main.rs
.\main.exe
rustc --edition=2024 --test main.rs
.\main.exe
```

## 참고 자료

- [rustup 설치 페이지](https://rustup.rs/)
- [The Book: 설치](https://doc.rust-lang.org/book/ch01-01-installation.html)
- [rustup 설명서](https://rust-lang.github.io/rustup/)
- [에디션 가이드](https://doc.rust-lang.org/edition-guide/)
- [rust-analyzer 사용자 매뉴얼](https://rust-analyzer.github.io/manual.html)
