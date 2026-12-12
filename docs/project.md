# 실전 프로젝트

배운 내용을 모아 실제로 쓸 수 있는 프로그램을 만들어 봅니다. 이 장에서는 명령줄 할 일(todo) 도구, 간단한 웹 서버, 그리고 릴리스 빌드와 배포를 다룹니다. 핵심은 **로직과 입출력을 분리**하는 것입니다. 테스트하기 쉬운 순수 로직은 라이브러리 코드로 두고, `clap`이나 `axum` 같은 껍데기는 얇게 유지합니다.

## 프로젝트 구조

```text
todo-app/
  Cargo.toml
  src/
    lib.rs      할 일 목록 로직 (테스트 대상)
    main.rs     clap CLI 진입점
  tests/
    cli.rs      통합 테스트
```

| 파일 | 역할 |
| --- | --- |
| `src/lib.rs` | 외부 의존성 없는 핵심 로직 |
| `src/main.rs` | 인자 파싱, 파일 읽기/쓰기, 출력 |
| `tests/` | 공개 API만 사용하는 통합 테스트 |

## 명령줄 도구 만들기 (clap)

```toml
[package]
name = "todo-app"
version = "0.1.0"
edition = "2024"

[dependencies]
clap = { version = "4", features = ["derive"] }
```

서브커맨드는 `enum`으로 표현합니다.

```rust,ignore
use clap::{Parser, Subcommand};
use todo_app::TodoList;

#[derive(Parser)]
#[command(version, about = "간단한 할 일 관리자")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 할 일 추가
    Add { title: String },
    /// 할 일 완료 처리
    Done { id: usize },
    /// 목록 보기
    List,
}

fn main() {
    let cli = Cli::parse();
    let mut list = TodoList::default();
    match cli.command {
        Command::Add { title } => {
            let id = list.add(&title);
            println!("추가됨: #{id}");
        }
        Command::Done { id } => match list.complete(id) {
            Ok(()) => println!("완료: #{id}"),
            Err(e) => eprintln!("오류: {e}"),
        },
        Command::List => print!("{}", list.render()),
    }
}
```

실제 도구는 목록을 파일(예: JSON)에 저장해야 상태가 유지됩니다. `serde_json`으로 `TodoList`를 저장하고 불러오면 됩니다.

## 간단한 웹 서버 만들기 (axum)

`axum`은 Tokio 위에서 동작하는 웹 프레임워크입니다.

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
```

```rust,ignore
use axum::{Json, Router, extract::Path, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

async fn hello(Path(name): Path<String>) -> String {
    format!("안녕하세요, {name}!")
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .route("/hello/{name}", get(hello));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

- 핸들러는 `async fn`이며 반환 타입이 `IntoResponse`를 구현하면 됩니다.
- `Path`, `Query`, `Json` 같은 **추출기(extractor)**가 요청을 타입으로 변환합니다.
- 공유 상태는 `State<Arc<Mutex<T>>>`로 전달합니다.
- axum 0.7까지는 경로 매개변수를 `/:name`으로 썼고, 0.8부터 `/{name}`입니다.

## 프로젝트 배포와 릴리스 빌드

`cargo build --release`는 최적화된 실행 파일을 `target\release\`에 만듭니다. 크기와 속도를 더 조정하려면 `Cargo.toml`의 프로필을 설정합니다.

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true
panic = "abort"
```

```powershell
cargo test
cargo build --release
.\target\release\todo-app.exe add "Rust 공부"
Get-Item .\target\release\todo-app.exe | Select-Object Name, Length
cargo install --path .
```

| 옵션 | 효과 |
| --- | --- |
| `opt-level = 3` | 최대 최적화 |
| `lto = true` | 링크 타임 최적화로 크기·속도 개선 |
| `codegen-units = 1` | 더 좋은 최적화, 빌드는 느려짐 |
| `strip = true` | 디버그 심볼 제거 |
| `panic = "abort"` | 언와인딩 코드를 없애 크기 감소 |

Windows 단일 실행 파일은 `.exe` 하나만 복사해서 배포할 수 있습니다. 다른 OS용은 `rustup target add`와 `--target` 옵션으로 크로스 컴파일하고, 서버라면 Docker 이미지나 `systemd` 서비스로 감싸 운영합니다.

## 완전한 예제

CLI의 핵심인 할 일 목록 로직입니다. 외부 크레이트 없이 추가·완료·삭제·렌더링과 간단한 텍스트 직렬화까지 구현합니다.

```rust
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct Todo {
    id: usize,
    title: String,
    done: bool,
}

#[derive(Debug, PartialEq)]
enum TodoError {
    NotFound(usize),
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TodoError::NotFound(id) => write!(f, "#{id} 항목을 찾을 수 없습니다"),
        }
    }
}

#[derive(Default)]
struct TodoList {
    items: Vec<Todo>,
    next_id: usize,
}

impl TodoList {
    fn add(&mut self, title: &str) -> usize {
        self.next_id += 1;
        self.items.push(Todo { id: self.next_id, title: title.to_string(), done: false });
        self.next_id
    }

    fn complete(&mut self, id: usize) -> Result<(), TodoError> {
        let item = self.items.iter_mut().find(|t| t.id == id).ok_or(TodoError::NotFound(id))?;
        item.done = true;
        Ok(())
    }

    fn remove(&mut self, id: usize) -> Result<Todo, TodoError> {
        let pos = self.items.iter().position(|t| t.id == id).ok_or(TodoError::NotFound(id))?;
        Ok(self.items.remove(pos))
    }

    fn render(&self) -> String {
        let mut s = String::new();
        for t in &self.items {
            let mark = if t.done { "x" } else { " " };
            s.push_str(&format!("[{mark}] #{} {}\n", t.id, t.title));
        }
        s
    }

    fn pending(&self) -> usize {
        self.items.iter().filter(|t| !t.done).count()
    }
}

fn main() {
    let mut list = TodoList::default();
    list.add("Rust 공부");
    let b = list.add("장보기");
    list.complete(b).unwrap();
    print!("{}", list.render());
    println!("남은 일: {}", list.pending());
    if let Err(e) = list.complete(99) {
        println!("오류: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_complete_remove() {
        let mut l = TodoList::default();
        let a = l.add("a");
        let b = l.add("b");
        assert_eq!((a, b), (1, 2));
        l.complete(a).unwrap();
        assert_eq!(l.pending(), 1);
        assert_eq!(l.remove(b).unwrap().title, "b");
        assert_eq!(l.items.len(), 1);
    }

    #[test]
    fn missing_id_is_error() {
        let mut l = TodoList::default();
        assert_eq!(l.complete(3), Err(TodoError::NotFound(3)));
        assert!(l.remove(3).is_err());
    }

    #[test]
    fn renders_lines() {
        let mut l = TodoList::default();
        l.add("x");
        l.complete(1).unwrap();
        l.add("y");
        assert_eq!(l.render(), "[x] #1 x\n[ ] #2 y\n");
    }
}
```

## 단어 수 세기 예제

`wc` 같은 도구의 핵심 로직입니다. 표준 입력은 읽지 않고 문자열을 받아 처리하므로 테스트가 쉽습니다.

```rust
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
struct Stats {
    lines: usize,
    words: usize,
    chars: usize,
}

fn count(text: &str) -> Stats {
    Stats {
        lines: text.lines().count(),
        words: text.split_whitespace().count(),
        chars: text.chars().count(),
    }
}

fn frequencies(text: &str) -> BTreeMap<String, usize> {
    let mut map = BTreeMap::new();
    for w in text.split_whitespace() {
        let w = w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        if !w.is_empty() {
            *map.entry(w).or_insert(0) += 1;
        }
    }
    map
}

fn main() {
    let text = "Rust is fun.\nRust is fast!";
    println!("{:?}", count(text));
    for (w, n) in frequencies(text) {
        println!("{w}: {n}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_basic() {
        assert_eq!(count("a b\nc"), Stats { lines: 2, words: 3, chars: 5 });
        assert_eq!(count(""), Stats { lines: 0, words: 0, chars: 0 });
    }

    #[test]
    fn counts_frequencies() {
        let f = frequencies("Rust, rust! Go");
        assert_eq!(f["rust"], 2);
        assert_eq!(f["go"], 1);
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 project.rs -o project.exe
.\project.exe
rustc --edition=2024 --test project.rs -o project_test.exe
.\project_test.exe
```

## 참고 자료

- [The Rust Book: 프로젝트 만들기](https://doc.rust-lang.org/book/ch12-00-an-io-project.html)
- [clap derive 튜토리얼](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html)
- [axum 문서](https://docs.rs/axum/latest/axum/)
- [Cargo Book: 프로필](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [Command Line Applications in Rust](https://rust-cli.github.io/book/)
