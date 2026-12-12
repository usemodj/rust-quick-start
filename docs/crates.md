# 유용한 크레이트 사용하기

Rust의 생태계는 **크레이트(crate)** 단위로 공유됩니다. 표준 라이브러리는 의도적으로 작게 유지되므로, 직렬화·난수·명령줄 파싱·HTTP 같은 기능은 [crates.io](https://crates.io)에 있는 크레이트를 `Cargo.toml`에 추가해서 사용합니다. 이 장에서는 대표적인 크레이트 네 가지를 맛보고, 좋은 크레이트를 고르고 문서를 읽는 방법을 정리합니다. 외부 크레이트 없이도 원리를 이해할 수 있도록 표준 라이브러리만 쓴 작은 인자 파서와 난수 생성기도 함께 만듭니다.

## 크레이트 추가하기

`cargo add 이름`을 실행하거나 `Cargo.toml`의 `[dependencies]`에 직접 적습니다.

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rand = "0.9"
clap = { version = "4", features = ["derive"] }
reqwest = { version = "0.12", features = ["json", "blocking"] }
```

- 버전 `"1"`은 `^1.0.0`, 즉 SemVer 호환 최신 버전을 뜻합니다.
- `features`는 선택 기능입니다. 필요한 것만 켜면 빌드가 빨라집니다.
- `Cargo.lock`은 실제로 쓰인 정확한 버전을 기록합니다. 실행 파일 프로젝트는 커밋하세요.

## serde: 직렬화와 역직렬화

`serde`는 데이터 구조를 JSON, TOML, YAML 등 여러 형식으로 변환하는 프레임워크입니다. `derive` 매크로 한 줄이면 구조체가 변환 가능해집니다.

```rust,ignore
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct User {
    name: String,
    age: u8,
}

fn main() -> Result<(), serde_json::Error> {
    let user = User { name: "하나".into(), age: 20 };
    let json = serde_json::to_string(&user)?;
    println!("{json}");
    let back: User = serde_json::from_str(&json)?;
    println!("{back:?}");
    Ok(())
}
```

## rand: 난수

```rust,ignore
use rand::Rng;

fn main() {
    let mut rng = rand::rng();
    let n: u32 = rng.random_range(1..=100);
    let coin: bool = rng.random();
    println!("{n} {coin}");
}
```

0.8 이하 버전에서는 `rand::thread_rng()`와 `gen_range`를 사용했습니다. 메이저/마이너 버전에 따라 API 이름이 바뀔 수 있으니 docs.rs의 해당 버전 문서를 확인하세요.

## clap: 명령줄 인자

```rust,ignore
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about = "인사 프로그램")]
struct Args {
    /// 인사할 이름
    #[arg(short, long)]
    name: String,

    /// 반복 횟수
    #[arg(short, long, default_value_t = 1)]
    count: u8,
}

fn main() {
    let args = Args::parse();
    for _ in 0..args.count {
        println!("안녕하세요, {}!", args.name);
    }
}
```

## reqwest: HTTP 클라이언트

```rust,ignore
#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let body = reqwest::get("https://www.rust-lang.org")
        .await?
        .text()
        .await?;
    println!("{} bytes", body.len());
    Ok(())
}
```

`reqwest`는 기본이 비동기이며 Tokio 런타임이 필요합니다. 동기 방식이 필요하면 `blocking` 기능을 켜고 `reqwest::blocking::get`을 사용합니다.

| 크레이트 | 용도 | 핵심 API |
| --- | --- | --- |
| `serde` | 직렬화 프레임워크 | `Serialize`, `Deserialize` |
| `serde_json` | JSON 형식 | `to_string`, `from_str` |
| `rand` | 난수 | `rng()`, `random_range` |
| `clap` | 명령줄 파싱 | `#[derive(Parser)]` |
| `reqwest` | HTTP 클라이언트 | `get`, `Client` |

## 크레이트 고르는 법과 문서 읽기

- **다운로드 수와 최근 업데이트**: crates.io에서 최근 릴리스 날짜와 누적 다운로드를 확인합니다.
- **역의존성(reverse dependencies)**: 많은 크레이트가 쓰는 라이브러리일수록 검증되었을 가능성이 큽니다.
- **lib.rs와 Blessed.rs**: 분야별 추천 크레이트 목록을 제공합니다.
- **라이선스**: MIT/Apache-2.0 이중 라이선스가 흔합니다.
- **docs.rs**: 모든 공개 크레이트의 API 문서가 자동 생성됩니다. 맨 위 설명과 예제, `Modules`, `Structs`, `Traits` 순으로 훑으세요.
- **`cargo doc --open`**: 내 프로젝트와 의존성 문서를 로컬에서 엽니다.
- **보안 점검**: `cargo audit`로 알려진 취약점을 확인할 수 있습니다.
- 의존성은 적을수록 좋습니다. 표준 라이브러리로 충분하면 추가하지 마세요.

## 완전한 예제

외부 크레이트 없이 `clap`의 아주 작은 흉내를 내는 인자 파서입니다. `--name 값`, `--count=3`, `-v` 같은 형태를 해석하고 오류를 `Result`로 돌려줍니다.

```rust
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
struct Args {
    flags: Vec<String>,
    options: HashMap<String, String>,
    positional: Vec<String>,
}

#[derive(Debug, PartialEq)]
enum ArgError {
    MissingValue(String),
}

fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Args, ArgError> {
    let mut out = Args { flags: vec![], options: HashMap::new(), positional: vec![] };
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        if let Some(rest) = arg.strip_prefix("--") {
            if let Some((k, v)) = rest.split_once('=') {
                out.options.insert(k.to_string(), v.to_string());
            } else {
                match it.next() {
                    Some(v) => {
                        out.options.insert(rest.to_string(), v);
                    }
                    None => return Err(ArgError::MissingValue(rest.to_string())),
                }
            }
        } else if let Some(short) = arg.strip_prefix('-').filter(|s| !s.is_empty()) {
            out.flags.push(short.to_string());
        } else {
            out.positional.push(arg);
        }
    }
    Ok(out)
}

fn main() {
    let argv = std::env::args().skip(1);
    match parse_args(argv) {
        Ok(a) => println!("{a:?}"),
        Err(e) => println!("error: {e:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_all_kinds() {
        let a = parse_args(v(&["--name", "하나", "--count=3", "-v", "file.txt"])).unwrap();
        assert_eq!(a.options["name"], "하나");
        assert_eq!(a.options["count"], "3");
        assert_eq!(a.flags, vec!["v"]);
        assert_eq!(a.positional, vec!["file.txt"]);
    }

    #[test]
    fn reports_missing_value() {
        assert_eq!(
            parse_args(v(&["--name"])),
            Err(ArgError::MissingValue("name".into()))
        );
    }
}
```

## 선형 합동 난수 생성기 예제

`rand` 크레이트가 하는 일의 가장 단순한 형태인 LCG(선형 합동 생성기)입니다. 같은 시드는 항상 같은 수열을 만들기 때문에 테스트하기 쉽습니다. 암호학적으로 안전하지 않으므로 실제 용도에는 `rand`를 쓰세요.

```rust
struct Lcg {
    state: u64,
}

impl Lcg {
    fn new(seed: u64) -> Self {
        Lcg { state: seed }
    }

    fn next_u32(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.state >> 33) as u32
    }

    fn range(&mut self, lo: u32, hi: u32) -> u32 {
        lo + self.next_u32() % (hi - lo)
    }
}

fn main() {
    let mut rng = Lcg::new(42);
    let rolls: Vec<u32> = (0..5).map(|_| rng.range(1, 7)).collect();
    println!("{rolls:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = Lcg::new(7);
        let mut b = Lcg::new(7);
        for _ in 0..10 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
    }

    #[test]
    fn range_is_bounded() {
        let mut r = Lcg::new(1);
        for _ in 0..1000 {
            let n = r.range(1, 7);
            assert!((1..7).contains(&n));
        }
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 crates.rs -o crates.exe
.\crates.exe --name Hana --count=3 -v
rustc --edition=2024 --test crates.rs -o crates_test.exe
.\crates_test.exe
cargo add serde --features derive
cargo doc --open
```

## 참고 자료

- [crates.io](https://crates.io)
- [docs.rs](https://docs.rs)
- [Serde 공식 사이트](https://serde.rs)
- [clap 문서](https://docs.rs/clap/latest/clap/)
- [Rand Book](https://rust-random.github.io/book/)
- [Blessed.rs](https://blessed.rs)
- [The Cargo Book: 의존성 지정](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)
