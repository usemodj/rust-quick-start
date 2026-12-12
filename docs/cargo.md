# Cargo 사용법

Cargo는 Rust의 공식 빌드 시스템이자 패키지 관리자다. 프로젝트 생성, 컴파일, 의존성 내려받기, 테스트, 문서 생성, 배포까지 대부분의 작업을 하나의 명령으로 처리한다. 실무에서는 `rustc`를 직접 호출하는 일이 거의 없고 Cargo를 통해 작업한다. 이 장에서는 핵심 명령과 프로젝트 구조, 빌드 프로필, 의존성 관리, 보조 도구를 정리한다.

## Cargo란 무엇인가

Cargo가 하는 일은 다음과 같다.

- `rustc`를 올바른 옵션으로 호출해 빌드한다.
- `Cargo.toml`에 적힌 의존성을 crates.io에서 내려받고 버전을 고정한다.
- 테스트, 벤치마크, 문서 생성, 포맷, 린트 같은 작업을 일관된 명령으로 제공한다.
- 증분 빌드로 바뀐 부분만 다시 컴파일한다.

## 프로젝트 만들기와 기본 명령

```powershell
cargo new hello_cargo        # 실행 파일 프로젝트 (바이너리)
cargo new my_lib --lib       # 라이브러리 프로젝트
cd hello_cargo
cargo build                  # 빌드 (target\debug)
cargo run                    # 빌드 후 실행
cargo check                  # 코드 검사만 (실행 파일 생성 안 함, 빠름)
```

| 명령 | 설명 |
| --- | --- |
| `cargo new <이름>` | 새 패키지와 git 저장소를 만든다 |
| `cargo init` | 현재 폴더를 패키지로 초기화한다 |
| `cargo build` | 컴파일한다 |
| `cargo run` | 컴파일하고 실행한다 |
| `cargo check` | 타입 검사만 해 빠르게 오류를 확인한다 |
| `cargo clean` | `target` 폴더를 삭제한다 |

개발 중에는 `cargo check`를 자주 쓴다. 기계어 생성을 건너뛰므로 `cargo build`보다 훨씬 빠르다.

## 프로젝트 구조

`cargo new hello_cargo`가 만드는 구조는 다음과 같다.

```text
hello_cargo/
├── Cargo.toml
├── .gitignore
└── src/
    └── main.rs
```

빌드하면 `Cargo.lock`과 `target/`이 추가로 생긴다.

| 항목 | 역할 |
| --- | --- |
| `Cargo.toml` | 패키지 이름, 버전, 에디션, 의존성을 적는 매니페스트 |
| `Cargo.lock` | 실제로 해석된 의존성 버전 기록. 직접 수정하지 않는다 |
| `src/main.rs` | 바이너리 크레이트의 진입점 |
| `src/lib.rs` | 라이브러리 크레이트의 진입점 |
| `target/` | 빌드 산출물. 버전 관리에서 제외한다(`.gitignore`) |
| `tests/` | 통합 테스트 |
| `examples/`, `benches/` | 예제와 벤치마크 |

### Cargo.toml 읽기

```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

[dependencies]
```

- `[package]`: 패키지 메타데이터. `edition`은 언어 에디션을 정한다.
- `[dependencies]`: 의존하는 크레이트 목록.
- TOML은 `키 = 값` 형식이며 `[섹션]`으로 묶는다.

애플리케이션은 `Cargo.lock`을 저장소에 커밋해 재현 가능한 빌드를 보장하는 것이 일반적이다.

## 디버그 빌드와 릴리스 빌드

```powershell
cargo build              # 디버그: target\debug\
cargo build --release    # 릴리스: target\release\
cargo run --release
```

| 구분 | 디버그 | 릴리스 |
| --- | --- | --- |
| 최적화 | 없음 (opt-level 0) | 높음 (opt-level 3) |
| 컴파일 시간 | 빠름 | 느림 |
| 실행 속도 | 느림 | 빠름 |
| 정수 오버플로 검사 | 켜짐 (패닉) | 꺼짐 (값이 감김) |
| 디버그 정보 | 포함 | 기본 미포함 |

성능 측정은 반드시 `--release`로 한다. 디버그 빌드의 속도로 Rust가 느리다고 판단하는 것이 흔한 실수다. 프로필은 `Cargo.toml`에서 조절할 수 있다.

```toml
[profile.release]
opt-level = 3
lto = true
strip = true
```

## 의존성 추가와 crates.io

외부 라이브러리(크레이트)는 [crates.io](https://crates.io)에서 받는다. 의존성을 추가하는 두 가지 방법이 있다.

```powershell
cargo add rand        # Cargo.toml 에 자동으로 추가
cargo add serde --features derive
cargo remove rand
cargo update          # Cargo.lock 의 버전을 호환 범위에서 갱신
```

직접 `Cargo.toml`을 편집해도 된다.

```toml
[dependencies]
rand = "0.9"
serde = { version = "1", features = ["derive"] }
```

버전 `"0.9"`는 **SemVer 호환 범위**(`^0.9`)를 뜻한다. `0.9.x` 중 최신 버전은 허용하지만 `0.10`은 허용하지 않는다. 이 튜토리얼의 예제는 외부 크레이트 없이 표준 라이브러리만 사용한다.

## 테스트, 문서, 포맷, 린트

```powershell
cargo test            # 단위·통합·문서 테스트 실행
cargo doc --open      # 문서를 생성해 브라우저로 열기
cargo fmt             # rustfmt로 코드 정렬
cargo clippy          # 린터: 관용적이지 않은 코드 지적
cargo fix             # 자동으로 고칠 수 있는 경고 수정
```

`cargo clippy`와 `cargo fmt`는 rustup 구성 요소이므로 설치되어 있지 않으면 `rustup component add clippy rustfmt`로 추가한다. 협업 프로젝트에서는 CI에서 `cargo fmt --check`와 `cargo clippy -- -D warnings`를 돌리는 것이 일반적이다.

## 워크스페이스 개요

여러 패키지를 하나의 저장소에서 함께 관리할 때 **워크스페이스**를 쓴다. 루트 `Cargo.toml`에 멤버를 나열한다.

```toml
[workspace]
members = ["app", "core"]
resolver = "3"
```

- 모든 멤버가 하나의 `Cargo.lock`과 `target/` 폴더를 공유해 중복 컴파일을 줄인다.
- `cargo build -p app`처럼 패키지를 지정할 수 있다.
- 공통 의존성 버전은 `[workspace.dependencies]`에서 한 번만 정의할 수 있다.

## 완전한 예제

Cargo 프로젝트의 `src/main.rs`로 쓸 만한 구조의 프로그램이다. 매니페스트에서 읽는 값은 `env!("CARGO_PKG_NAME")`처럼 Cargo가 제공하지만, 이 예제는 `rustc`로 단독 컴파일되어야 하므로 `option_env!`로 처리한다.

```rust
fn package_name() -> &'static str {
    option_env!("CARGO_PKG_NAME").unwrap_or("standalone")
}

fn build_kind() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}

fn banner() -> String {
    format!("{} ({} 빌드)", package_name(), build_kind())
}

fn main() {
    println!("{}", banner());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_mentions_package() {
        assert!(banner().contains(package_name()));
    }

    #[test]
    fn build_kind_is_known() {
        assert!(["debug", "release"].contains(&build_kind()));
    }
}
```

Cargo로 실행하면 `cargo run`은 패키지 이름을, `rustc`로 직접 컴파일하면 `standalone`을 출력한다.

## 자주 쓰는 흐름

- 개발 중: `cargo check` → 수정 → `cargo test` → `cargo run`
- 제출 전: `cargo fmt` → `cargo clippy` → `cargo test`
- 배포: `cargo build --release` 후 `target\release`의 실행 파일 배포

## PowerShell에서 테스트

```powershell
$dir = Join-Path $env:TEMP "rust-cargo"
New-Item -ItemType Directory -Force $dir | Out-Null
Set-Location $dir
# main.rs 에 위 예제를 저장한 뒤
rustc --edition=2024 main.rs
.\main.exe
rustc --edition=2024 --test main.rs
.\main.exe
# Cargo 프로젝트라면
cargo test
```

## 참고 자료

- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [The Book: Cargo 소개](https://doc.rust-lang.org/book/ch01-03-hello-cargo.html)
- [Cargo 명령어 목록](https://doc.rust-lang.org/cargo/commands/index.html)
- [crates.io](https://crates.io/)
- [Rust by Example: Cargo](https://doc.rust-lang.org/rust-by-example/cargo.html)
