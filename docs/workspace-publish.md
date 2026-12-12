# 워크스페이스와 crates.io 배포

프로젝트가 커지면 코드를 **라이브러리 크레이트**와 **실행 파일 크레이트**로 나누고, 여러 크레이트를 한 저장소에서 함께 관리하게 됩니다. 이때 쓰는 것이 Cargo **워크스페이스**입니다. 그리고 만든 라이브러리를 다른 사람이 `cargo add`로 쓸 수 있게 하려면 [crates.io](https://crates.io)에 **배포(publish)** 합니다. 이 장에서는 워크스페이스를 구성하는 법, 의존성과 메타데이터를 공유하는 법, crates.io에 크레이트를 올리고 관리하는 전 과정을 설명합니다. 15장(모듈 시스템)과 4장(Cargo 사용법)의 워크스페이스 소개를 이어서 자세히 다룹니다.

## 워크스페이스가 필요한 이유

워크스페이스는 **하나의 `Cargo.lock`과 하나의 `target` 디렉터리를 공유하는 패키지 묶음**입니다.

| 장점 | 설명 |
| --- | --- |
| 빌드 캐시 공유 | 공통 의존성을 한 번만 컴파일 |
| 버전 일관성 | `Cargo.lock`이 하나라서 멤버 간 의존성 버전이 어긋나지 않음 |
| 한 번에 실행 | 루트에서 `cargo test --workspace`로 전체 검증 |
| 관심사 분리 | 핵심 로직(lib)과 CLI·서버(bin)를 따로 테스트·배포 |

## 워크스페이스 만들기

예제로 `textkit`(라이브러리)과 `textkit-cli`(명령줄 도구)를 가진 워크스페이스를 만듭니다.

```powershell
mkdir textkit-workspace
cd textkit-workspace
cargo new crates/textkit --lib
cargo new crates/textkit-cli
```

루트에는 `[workspace]`만 있는 **가상 매니페스트** `Cargo.toml`을 만듭니다. 루트 자체는 패키지가 아니므로 `[package]`가 없습니다.

```toml
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT OR Apache-2.0"
repository = "https://github.com/내계정/textkit"
authors = ["내 이름 <me@example.com>"]

[workspace.dependencies]
textkit = { path = "crates/textkit", version = "0.1.0" }
serde = { version = "1", features = ["derive"] }
```

```text
textkit-workspace/
├── Cargo.toml          # 가상 매니페스트
├── Cargo.lock          # 전체가 공유
├── target/             # 전체가 공유
└── crates/
    ├── textkit/        # 라이브러리 (배포 대상)
    │   ├── Cargo.toml
    │   └── src/lib.rs
    └── textkit-cli/    # 실행 파일
        ├── Cargo.toml
        └── src/main.rs
```

- `members`에는 글롭(`crates/*`)을 쓸 수 있고, `exclude`로 일부를 빼거나 `default-members`로 `cargo build`의 기본 대상을 줄일 수 있습니다.
- 가상 매니페스트에서는 `resolver`를 직접 적어야 합니다. 2024 에디션의 기본값에 해당하는 `"3"`을 권장합니다.

## 멤버 크레이트 설정과 공유

멤버는 `.workspace = true`로 루트 값을 **상속**합니다. 버전과 라이선스를 한곳에서만 바꾸면 됩니다.

```toml
# crates/textkit/Cargo.toml
[package]
name = "textkit"
description = "텍스트 처리를 위한 작은 유틸리티 모음"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true
readme = "README.md"
keywords = ["text", "string", "utility"]
categories = ["text-processing"]

[dependencies]
serde.workspace = true
```

```toml
# crates/textkit-cli/Cargo.toml
[package]
name = "textkit-cli"
version.workspace = true
edition.workspace = true
license.workspace = true
publish = false          # crates.io에 올리지 않음

[dependencies]
textkit.workspace = true
```

| 설정 | 의미 |
| --- | --- |
| `[workspace.package]` | 멤버가 `필드.workspace = true`로 상속할 공통 메타데이터 |
| `[workspace.dependencies]` | 공통 의존성 버전을 한 번만 선언 |
| `serde.workspace = true` | 루트에 선언된 의존성을 그대로 사용 |
| `serde = { workspace = true, features = ["rc"] }` | 루트 선언에 **기능만 추가** |
| `publish = false` | 실수로 배포되는 것을 막음 |

**경로 의존성에는 `version`을 함께 적어야 합니다.** `path`만 있으면 로컬 개발에서는 동작하지만, crates.io에 올릴 때는 경로가 의미가 없으므로 배포가 거부됩니다. `path`와 `version`을 함께 쓰면 로컬에서는 경로를, 배포된 후에는 crates.io의 해당 버전을 사용합니다.

## 워크스페이스에서 자주 쓰는 명령

| 명령 | 설명 |
| --- | --- |
| `cargo build --workspace` | 모든 멤버 빌드 |
| `cargo test --workspace` | 모든 멤버 테스트 |
| `cargo test -p textkit` | 특정 패키지(`-p`)만 테스트 |
| `cargo run -p textkit-cli -- 인자` | 특정 실행 파일 실행 |
| `cargo clippy --workspace --all-targets` | 전체 린트 |
| `cargo fmt --all` | 전체 포맷 |
| `cargo tree -p textkit-cli` | 의존성 트리 확인 |
| `cargo doc --workspace --no-deps --open` | 문서 생성 후 열기 |

## 예제: 3개 크레이트 워크스페이스 따라 하기

텍스트 통계를 계산하는 작은 프로젝트를 **핵심(core) → 라이브러리 → CLI** 3계층으로 나눕니다. 아래 파일을 그대로 만들면 동작합니다.

```text
textkit-workspace/
├── Cargo.toml
└── crates/
    ├── textkit-core/    # 가장 아래 계층: 단어·글자 수 (배포)
    │   ├── Cargo.toml
    │   └── src/lib.rs
    ├── textkit/         # core를 재공개하고 기능을 더함 (배포)
    │   ├── Cargo.toml
    │   └── src/lib.rs
    └── textkit-cli/     # 명령줄 도구 (배포 안 함)
        ├── Cargo.toml
        └── src/main.rs
```

의존 방향은 `textkit-cli → textkit → textkit-core`로 **한 방향**입니다. 아래 계층은 위 계층을 알지 못하므로 순환 의존이 생기지 않습니다.

### 1. 루트 Cargo.toml

```toml
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT OR Apache-2.0"

[workspace.dependencies]
textkit-core = { path = "crates/textkit-core", version = "0.1.0" }
textkit = { path = "crates/textkit", version = "0.1.0" }
```

### 2. textkit-core: 가장 아래 계층

```toml
# crates/textkit-core/Cargo.toml
[package]
name = "textkit-core"
description = "textkit의 핵심 통계 함수"
version.workspace = true
edition.workspace = true
license.workspace = true
```

```rust,ignore
// crates/textkit-core/src/lib.rs
/// 공백으로 구분한 단어 수
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// 공백을 제외한 글자(문자) 수
pub fn char_count(text: &str) -> usize {
    text.chars().filter(|c| !c.is_whitespace()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_and_chars() {
        assert_eq!(word_count("rust 러스트  언어"), 3);
        assert_eq!(char_count("a b 러"), 3);
        assert_eq!(word_count(""), 0);
    }
}
```

### 3. textkit: core를 사용하고 재공개

```toml
# crates/textkit/Cargo.toml
[package]
name = "textkit"
description = "텍스트 처리를 위한 작은 유틸리티 모음"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
textkit-core.workspace = true
```

```rust,ignore
// crates/textkit/src/lib.rs
pub use textkit_core::{char_count, word_count};

/// 단어 순서를 뒤집는다.
pub fn reverse_words(text: &str) -> String {
    text.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

/// 단어 수와 글자 수를 한 줄로 요약한다.
pub fn summary(text: &str) -> String {
    format!("단어 {}개, 글자 {}자", word_count(text), char_count(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverses_words() {
        assert_eq!(reverse_words("a b c"), "c b a");
    }

    #[test]
    fn summary_uses_core() {
        assert_eq!(summary("rust 러스트"), "단어 2개, 글자 7자");
    }
}
```

`pub use`로 `word_count`, `char_count`를 **재공개**하면 사용자는 `textkit` 하나만 의존하면 됩니다. 내부를 `textkit-core`로 나눈 것은 구현 세부 사항으로 숨길 수 있습니다. 크레이트 이름의 `-`는 코드에서 `_`로 씁니다(`textkit_core`).

### 4. textkit-cli: 실행 파일

```toml
# crates/textkit-cli/Cargo.toml
[package]
name = "textkit-cli"
version.workspace = true
edition.workspace = true
license.workspace = true
publish = false

[dependencies]
textkit.workspace = true
```

```rust,ignore
// crates/textkit-cli/src/main.rs
use std::env;

fn main() {
    let text: String = env::args().skip(1).collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        eprintln!("사용법: textkit-cli <문장>");
        std::process::exit(1);
    }
    println!("{}", textkit::summary(&text));
    println!("{}", textkit::reverse_words(&text));
}
```

### 5. 빌드, 실행, 테스트

```powershell
cargo run -p textkit-cli -- hello rust 러스트
cargo test --workspace
cargo test -p textkit
cargo tree
```

```text
단어 3개, 글자 12자
러스트 rust hello
```

`cargo test --workspace`는 `textkit-core`(1개)와 `textkit`(2개)의 테스트를 한 번에 실행하고, `cargo test -p textkit`은 해당 패키지만 실행합니다. `cargo tree`로 의존 구조를 확인합니다.

```text
textkit v0.1.0 (...\crates\textkit)
└── textkit-core v0.1.0 (...\crates\textkit-core)

textkit-cli v0.1.0 (...\crates\textkit-cli)
└── textkit v0.1.0 (...\crates\textkit) (*)

textkit-core v0.1.0 (...\crates\textkit-core)
```

### 6. 이 구조에서 배포하기

```powershell
cargo publish -p textkit --dry-run
```

```text
error: failed to prepare local package for uploading

Caused by:
  no matching package named `textkit-core` found
  location searched: crates.io index
  required by package `textkit v0.1.0 (...)`
```

`textkit`이 의존하는 `textkit-core`가 아직 crates.io에 없으므로 **의존받는 크레이트를 먼저 올려야** 합니다. 한 크레이트씩 배포하려면 아래 순서를 지킵니다.

```powershell
cargo publish -p textkit-core
# crates.io에 반영될 때까지 잠시 기다린 뒤
cargo publish -p textkit
```

`textkit-cli`는 `publish = false`이므로 배포 대상이 아닙니다. 최신 Cargo에서는 아래 한 줄로 **의존 순서를 계산해 core → textkit 순서로 점검·배포**하며, `publish = false`인 `textkit-cli`는 건너뜁니다.

```powershell
cargo publish --workspace --dry-run
cargo publish --workspace
```

### 버전을 올릴 때

이 예제에서는 버전이 두 곳에 나옵니다. 둘을 **함께** 올려야 합니다.

| 위치 | 예 |
| --- | --- |
| `[workspace.package]`의 `version` | `"0.1.0"` → `"0.2.0"` |
| `[workspace.dependencies]`의 각 `version` | `version = "0.1.0"` → `version = "0.2.0"` |

`[workspace.package]`의 버전만 올리고 의존성 쪽 `version`을 놔두면, 배포된 `textkit`이 옛 버전의 `textkit-core`를 요구하게 되어 새 기능이 빠진 채로 해석될 수 있습니다.

### 구조를 나누는 기준

| 상황 | 권장 |
| --- | --- |
| 핵심 로직과 입출력(CLI, 웹)을 분리하고 싶다 | 라이브러리 크레이트 + 실행 파일 크레이트 |
| 여러 실행 파일이 같은 코드를 공유한다 | 공통 코드를 라이브러리 크레이트로 |
| 의존성이 무거운 기능을 선택적으로 쓰게 하고 싶다 | 크레이트를 나누거나 Cargo `features` 사용 |
| 크레이트가 작고 한 사람이 쓴다 | 굳이 나누지 말고 모듈로 분리(15장) |

## 배포 전에 준비할 것

### 1. 크레이트 이름과 메타데이터

crates.io의 크레이트 이름은 **먼저 등록한 사람이 가지며 중복될 수 없습니다.** `cargo search 이름`이나 crates.io에서 사용 중인지 먼저 확인하세요.

| 필드 | 필수 여부 | 설명 |
| --- | --- | --- |
| `name`, `version` | 필수 | 이름과 [SemVer](https://semver.org/lang/ko/) 버전 |
| `description` | 필수 | 검색 결과에 보이는 한두 줄 설명 |
| `license` 또는 `license-file` | 필수 | [SPDX](https://spdx.org/licenses/) 식별자 (예: `MIT OR Apache-2.0`) |
| `repository`, `homepage`, `documentation` | 권장 | 관련 링크 |
| `readme` | 권장 | crates.io 페이지에 표시할 README |
| `keywords` | 권장 | 최대 5개 |
| `categories` | 권장 | [crates.io 카테고리 목록](https://crates.io/category_slugs)에 있는 값만 허용 |
| `rust-version` | 권장 | 지원하는 최소 Rust 버전(MSRV) |

### 2. 문서화

`///`와 `//!` 문서 주석은 [docs.rs](https://docs.rs)가 **자동으로 문서 사이트로 빌드**합니다. 공개 항목에는 설명과 예제를 달고, 예제는 문서 테스트(`cargo test --doc`)로 검증되게 하세요. 라이브러리 루트에는 `#![warn(missing_docs)]`로 문서 누락을 경고할 수 있습니다.

````rust,ignore
//! `textkit`은 텍스트 처리를 위한 작은 유틸리티 모음입니다.
#![warn(missing_docs)]

/// 문자열에서 단어 수를 셉니다.
///
/// # Examples
///
/// ```
/// assert_eq!(textkit::word_count("hello rust world"), 3);
/// ```
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}
````

### 3. 버전 정하기

crates.io는 **SemVer**(`주.부.수`)를 따르며, Cargo의 `"1.2"`는 `^1.2`, 즉 `>=1.2.0, <2.0.0`을 뜻합니다.

| 변경 | 올릴 자리 | 예 |
| --- | --- | --- |
| 호환되지 않는 공개 API 변경 | 주(major) | 1.4.2 → 2.0.0 |
| 호환되는 기능 추가 | 부(minor) | 1.4.2 → 1.5.0 |
| 버그 수정 | 수(patch) | 1.4.2 → 1.4.3 |

`0.x` 버전은 부 버전이 올라가는 것을 호환되지 않는 변경으로 취급하므로, 안정화 전에는 `0.1.0`에서 시작해 자유롭게 바꿀 수 있습니다.

### 4. 포함될 파일 확인

`cargo package --list`로 배포 파일에 **무엇이 포함되는지** 먼저 봅니다. 기본적으로 `.gitignore`에 없는 소스 파일이 들어갑니다. `.env`나 큰 테스트 데이터, 비밀 키가 들어가지 않는지 반드시 확인하고, 필요하면 `exclude`나 `include`로 조정합니다.

```toml
[package]
exclude = ["tests/fixtures/*", ".github/", "*.env"]
```

## crates.io 계정과 토큰

1. [crates.io](https://crates.io)에 **GitHub 계정으로 로그인**하고, 계정 설정에서 **이메일을 인증**합니다(인증하지 않으면 배포할 수 없습니다).
2. [Account Settings → API Tokens](https://crates.io/settings/tokens)에서 토큰을 만듭니다. 권한 범위(`publish-new`, `publish-update` 등)와 만료일을 최소로 제한하세요.
3. 로컬에서 로그인합니다.

```powershell
cargo login
# 프롬프트에 토큰을 붙여 넣는다
```

토큰은 `~/.cargo/credentials.toml`에 저장됩니다. **토큰은 비밀번호와 같으므로** 저장소에 커밋하거나 채팅에 붙여 넣지 마세요. CI에서는 환경 변수 `CARGO_REGISTRY_TOKEN`을 비밀(secret)로 설정해 사용합니다.

## 배포 절차

배포 전 점검을 한 번에 실행합니다.

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo package -p textkit --list      # 포함될 파일 확인
cargo publish -p textkit --dry-run   # 패키징과 빌드 검증만 하고 업로드는 안 함
```

문제가 없으면 실제로 배포합니다.

```powershell
git status                            # 변경이 모두 커밋됐는지 확인
cargo publish -p textkit
git tag v0.1.0
git push origin v0.1.0
```

- `cargo publish`는 소스를 `.crate` 파일로 묶고, **깨끗한 환경에서 다시 빌드해 검증**한 뒤 업로드합니다. 커밋하지 않은 변경이 있으면 거부되며, 불가피할 때만 `--allow-dirty`를 씁니다.
- 업로드 후 몇 분 안에 `https://crates.io/crates/textkit`과 `https://docs.rs/textkit`에 나타납니다. 이후 다른 프로젝트에서 `cargo add textkit`으로 쓸 수 있습니다.

### 여러 크레이트를 배포할 때의 순서

멤버끼리 의존하면 **의존받는 크레이트를 먼저** 배포해야 합니다. 예를 들어 `textkit-core` ← `textkit` 구조라면 `textkit-core`를 올려 crates.io에 반영된 뒤 `textkit`을 올립니다. 최신 Cargo(1.90 이상)는 `cargo publish --workspace`로 **의존 순서를 계산해 한꺼번에 배포**할 수 있습니다. 한 번에 배포하더라도 `publish = false`가 아닌 멤버는 모두 대상이 된다는 점에 주의하세요.

## 배포 후 관리

### 배포는 되돌릴 수 없습니다

한 번 올린 버전은 **삭제하거나 덮어쓸 수 없습니다.** 문제가 있으면 `yank`로 새 프로젝트가 그 버전을 선택하지 않게 막고, 수정한 새 버전을 올립니다.

```powershell
cargo yank --version 0.1.0 textkit          # 새 의존성 해석에서 제외
cargo yank --version 0.1.0 --undo textkit   # 되돌리기
```

`yank`는 이미 `Cargo.lock`에 고정해 둔 사용자의 빌드는 깨뜨리지 않습니다. **비밀 정보가 실수로 올라갔다면 yank만으로는 부족**합니다. 해당 비밀(토큰, 키)을 즉시 폐기·교체하고 crates.io 팀에 연락하세요.

### 새 버전 릴리스 흐름

1. 변경 사항을 구현하고 `CHANGELOG.md`에 기록합니다.
2. `[workspace.package]`의 `version`을 SemVer에 맞게 올립니다. 경로 의존성의 `version`(`[workspace.dependencies]`)도 함께 올립니다.
3. `cargo test --workspace`, `cargo publish --dry-run`을 실행합니다.
4. 커밋, `cargo publish`, Git 태그를 만듭니다.

### 소유자와 자동화

- `cargo owner --add 계정 textkit`: 공동 소유자 추가
- CI에서 태그를 푸시할 때 자동 배포하려면 GitHub Actions를 쓰고, 장기 토큰 대신 crates.io의 **신뢰할 수 있는 게시(Trusted Publishing)** 로 단기 토큰을 발급받는 방식을 권장합니다.
- 바이너리 도구(`textkit-cli`)는 배포하면 사용자가 `cargo install textkit-cli`로 설치할 수 있습니다. 배포하지 않아도 `cargo install --path crates/textkit-cli`로 로컬에 설치할 수 있습니다.

## 흔한 실수

- 경로 의존성에 `version`을 쓰지 않아 `cargo publish`가 실패한다.
- `description`이나 `license`가 없어 업로드가 거부된다.
- `cargo package --list`를 확인하지 않아 `.env`나 큰 파일이 함께 올라간다.
- 배포 순서를 지키지 않아 아직 올라가지 않은 의존 크레이트를 찾지 못한다.
- 테스트용·내부용 크레이트에 `publish = false`를 빼먹는다.
- 이미 쓰인 버전 번호로 다시 배포하려 한다(버전은 재사용할 수 없다).
- 공개 API를 호환되지 않게 바꾸고 부·수 버전만 올려 사용자의 빌드를 깨뜨린다.
- 토큰을 저장소에 커밋하거나 로그에 출력한다.

## 완전한 예제

배포 시 필요한 **버전 올리기 로직**을 직접 구현한 예입니다. SemVer 문자열을 파싱하고 `major`/`minor`/`patch`를 올리는 작은 릴리스 도우미입니다. 단일 파일이라 `rustc`로 바로 실행·테스트할 수 있으며, 같은 코드를 워크스페이스의 `textkit` 라이브러리에 넣어도 됩니다.

```rust
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

#[derive(Debug, PartialEq, Eq)]
enum ParseError {
    WrongPartCount(usize),
    NotANumber(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::WrongPartCount(n) => write!(f, "버전은 '주.부.수' 3부분이어야 합니다 ({n}개)"),
            ParseError::NotANumber(s) => write!(f, "숫자가 아닙니다: {s}"),
        }
    }
}

impl FromStr for Version {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.trim().split('.').collect();
        if parts.len() != 3 {
            return Err(ParseError::WrongPartCount(parts.len()));
        }
        let num = |p: &str| p.parse::<u64>().map_err(|_| ParseError::NotANumber(p.to_string()));
        Ok(Version { major: num(parts[0])?, minor: num(parts[1])?, patch: num(parts[2])? })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

enum Bump {
    Major,
    Minor,
    Patch,
}

impl Version {
    fn bump(self, kind: Bump) -> Version {
        match kind {
            Bump::Major => Version { major: self.major + 1, minor: 0, patch: 0 },
            Bump::Minor => Version { minor: self.minor + 1, patch: 0, ..self },
            Bump::Patch => Version { patch: self.patch + 1, ..self },
        }
    }

    // 0.x 에서는 부 버전이 올라가면 호환되지 않는 변경으로 취급한다
    fn is_compatible_upgrade(self, newer: Version) -> bool {
        if newer < self {
            return false;
        }
        if self.major == 0 {
            newer.major == 0 && newer.minor == self.minor
        } else {
            newer.major == self.major
        }
    }
}

fn main() {
    let v: Version = "0.1.0".parse().unwrap();
    println!("현재: {v}");
    println!("patch: {}", v.bump(Bump::Patch));
    println!("minor: {}", v.bump(Bump::Minor));
    println!("major: {}", v.bump(Bump::Major));

    let stable: Version = "1.4.2".parse().unwrap();
    println!("{}", stable.is_compatible_upgrade("1.5.0".parse().unwrap()));
    println!("{}", stable.is_compatible_upgrade("2.0.0".parse().unwrap()));
    println!("{}", v.is_compatible_upgrade("0.2.0".parse().unwrap()));

    match "1.2".parse::<Version>() {
        Ok(v) => println!("{v}"),
        Err(e) => println!("오류: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        s.parse().unwrap()
    }

    #[test]
    fn parses_and_displays() {
        assert_eq!(v("1.2.3").to_string(), "1.2.3");
        assert_eq!(v(" 0.1.0 "), Version { major: 0, minor: 1, patch: 0 });
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!("1.2".parse::<Version>(), Err(ParseError::WrongPartCount(2)));
        assert_eq!("1.x.3".parse::<Version>(), Err(ParseError::NotANumber("x".into())));
    }

    #[test]
    fn bump_resets_lower_parts() {
        assert_eq!(v("1.4.2").bump(Bump::Patch), v("1.4.3"));
        assert_eq!(v("1.4.2").bump(Bump::Minor), v("1.5.0"));
        assert_eq!(v("1.4.2").bump(Bump::Major), v("2.0.0"));
    }

    #[test]
    fn compatibility_follows_semver_rules() {
        assert!(v("1.4.2").is_compatible_upgrade(v("1.9.0")));
        assert!(!v("1.4.2").is_compatible_upgrade(v("2.0.0")));
        assert!(!v("1.4.2").is_compatible_upgrade(v("1.4.1")));
        assert!(v("0.1.0").is_compatible_upgrade(v("0.1.5")));
        assert!(!v("0.1.0").is_compatible_upgrade(v("0.2.0")));
    }

    #[test]
    fn ordering_is_numeric_not_textual() {
        assert!(v("1.10.0") > v("1.9.0"));
    }
}
```

실행 결과:

```text
현재: 0.1.0
patch: 0.1.1
minor: 0.2.0
major: 1.0.0
true
false
false
오류: 버전은 '주.부.수' 3부분이어야 합니다 (2개)
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 workspace-publish.rs
.\workspace-publish.exe

rustc --edition=2024 --test workspace-publish.rs
.\workspace-publish.exe

# 워크스페이스에서 실제 배포 전 점검
cargo test --workspace
cargo publish -p textkit --dry-run
```

## 참고 자료

- [The Cargo Book - Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [The Cargo Book - Publishing on crates.io](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [The Cargo Book - Manifest(메타데이터)](https://doc.rust-lang.org/cargo/reference/manifest.html)
- [The Cargo Book - SemVer 호환성](https://doc.rust-lang.org/cargo/reference/semver.html)
- [The Rust Book - Cargo 워크스페이스와 crates.io](https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html)
- [crates.io 정책과 가이드](https://crates.io/policies)
- [docs.rs 문서 빌드](https://docs.rs/about)
