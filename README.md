
# Rust Quick Start

Rust 프로그래밍 튜토리얼 (axum 웹사이트). 각 장은 `docs\*.md`에 마크다운으로 작성되어 있으며, 설명·예제 코드·테스트·참고 자료를 포함합니다.

## 실행과 테스트

```powershell
cargo run          # http://127.0.0.1:3000 (.env의 BIND_ADDRESS, PORT로 변경)
cargo test         # 모든 마크다운 예제를 컴파일하고 테스트까지 실행
node --test tests/theme.test.cjs tests/sidebar.test.cjs
```

Linux에서는 Bash와 `flock`을 사용해 서버를 백그라운드에서 실행하고 정지할 수 있습니다.

```bash
./start-server.sh
./stop-server.sh
```

실행 스크립트는 서버를 빌드하며, 로그는 `target/server/server.log`에 저장됩니다.
정지 스크립트는 실행 스크립트로 시작한 서버만 정지합니다. 주소와 포트는 기존처럼 `.env` 또는 환경 변수로 설정합니다.

문서를 추가하려면 `docs\<slug>.md`를 만들고 `src\main.rs`의 `DOCUMENTS`에 `doc!` 항목을 등록하세요.
순수 `rust` 코드 블록은 `fn main`과 `#[cfg(test)]` 테스트를 갖춘 std 전용 완전한 프로그램이어야 합니다.

## 목차

### 1부. 시작하기
1. **Rust 소개**
   - Rust란 무엇인가, 어디에 쓰이는가
   - Rust의 특징: 안전성, 성능, 동시성
   - 이 튜토리얼의 구성과 학습 방법
2. **Rust 설치**
   - rustup으로 설치하기 (Windows / macOS / Linux)
   - 설치 확인: `rustc --version`, `cargo --version`
   - 툴체인 관리: stable / beta / nightly, `rustup update`
   - 편집기 설정: VS Code와 rust-analyzer
   - 설치 문제 해결 (Windows의 MSVC 빌드 도구 등)
3. **Hello, World!**
   - 첫 프로그램 작성과 `rustc`로 컴파일
   - `main` 함수와 `println!` 매크로 살펴보기
4. **Cargo 사용법**
   - Cargo란 무엇인가: 빌드 시스템이자 패키지 관리자
   - `cargo new`, `cargo build`, `cargo run`, `cargo check`
   - 프로젝트 구조: `Cargo.toml`, `src/`, `target/`, `Cargo.lock`
   - 디버그 빌드와 릴리스 빌드 (`--release`)
   - 의존성 추가와 crates.io (`cargo add`)
   - `cargo test`, `cargo doc`, `cargo fmt`, `cargo clippy`
   - 워크스페이스 개요

### 2부. 프로그래밍 기본 개념
5. **변수와 가변성**
   - `let`, 불변성이 기본, `mut`
   - 상수 `const`와 정적 변수 `static`
   - 섀도잉(shadowing)
6. **데이터 타입**
   - 스칼라 타입: 정수, 부동소수점, 불리언, 문자
   - 복합 타입: 튜플, 배열
   - 타입 추론과 타입 변환 (`as`, `parse`)
   - 정수 오버플로
7. **함수**
   - 함수 정의와 매개변수, 반환값
   - 문(statement)과 식(expression)
   - 주석과 문서 주석 (`///`)
8. **제어 흐름**
   - `if` / `else if` / `else`
   - 반복: `loop`, `while`, `for`, 범위 `..`
   - `break`, `continue`, 반복 레이블
9. **입출력과 간단한 프로그램 만들기**
   - 표준 입력 읽기, 문자열 파싱
   - 포맷 출력: `println!`, `format!`
   - 실습: 숫자 맞추기 게임

### 3부. Rust의 핵심 개념
10. **소유권(Ownership)**
    - 스택과 힙
    - 소유권 규칙과 이동(move)
    - `Clone`과 `Copy`
    - 함수와 소유권
11. **참조와 빌림(Borrowing)**
    - 불변 참조와 가변 참조
    - 빌림 규칙과 데이터 경합 방지
    - 댕글링 참조와 컴파일러 오류 읽기
12. **슬라이스**
    - 문자열 슬라이스 `&str`
    - 배열 슬라이스
13. **구조체(Struct)**
    - 구조체 정의와 인스턴스 생성
    - 튜플 구조체, 유닛 구조체
    - 메서드와 연관 함수 (`impl`)
    - `#[derive(Debug)]`
14. **열거형과 패턴 매칭**
    - `enum` 정의와 데이터를 가진 변형
    - `Option<T>`: null 대신 쓰는 타입
    - `match`, `if let`, `while let`, `let else`
15. **모듈과 패키지 관리**
    - 패키지, 크레이트, 모듈
    - 가시성 `pub`과 `use`
    - 모듈을 여러 파일로 분리하기
16. **컬렉션**
    - `Vec<T>`, `String`, `HashMap<K, V>`
    - 순회와 수정, 자주 쓰는 메서드
17. **오류 처리**
    - `panic!`과 복구 불가능한 오류
    - `Result<T, E>`와 `?` 연산자
    - 사용자 정의 오류 타입
    - 오류 처리 모범 사례
18. **테스트 작성하기**
    - 단위 테스트, 통합 테스트, 문서 테스트
    - `assert!` 계열 매크로와 `#[should_panic]`
    - 테스트 구성과 실행 방법
    - 준비·실행·검증, TDD 흐름, 표 기반 테스트

### 4부. 더 깊이 이해하기
19. **제네릭(Generics)**
    - 제네릭 함수, 구조체, 열거형
    - 단형성화와 성능
20. **트레이트(Trait)**
    - 트레이트 정의와 구현
    - 트레이트 바운드와 `where` 절
    - 표준 트레이트: `Display`, `PartialEq`, `Default`, `From`
    - 트레이트 객체 `dyn Trait`
21. **라이프타임(Lifetime)**
    - 라이프타임이 필요한 이유
    - 라이프타임 표기와 생략 규칙
    - 구조체의 라이프타임, `'static`
22. **클로저와 이터레이터**
    - 클로저와 환경 캡처 (`Fn`, `FnMut`, `FnOnce`)
    - `Iterator` 트레이트와 어댑터 (`map`, `filter`, `collect`)
    - 반복문과 이터레이터의 성능 비교
23. **스마트 포인터**
    - `Box<T>`
    - `Rc<T>`, `RefCell<T>`와 내부 가변성
    - `Drop`과 자원 해제
    - 순환 참조와 `Weak<T>`
24. **객체지향 프로그래밍**
    - 객체지향의 특징: 객체, 캡슐화, 상속, 다형성
    - Rust는 객체지향 언어인가: 구조체와 `impl`로 객체 표현하기
    - 캡슐화: `pub`과 비공개 필드, 접근자 메서드
    - 상속 대신 쓰는 방법: 트레이트 기본 구현과 컴포지션(합성)
    - 다형성: 트레이트 객체 `Box<dyn Trait>`와 제네릭 비교
    - 동적 디스패치와 정적 디스패치, 객체 안전성(object safety)
    - 상태 패턴 구현: 객체지향 방식과 Rust다운 방식(타입으로 상태 표현)
    - 실습: 도형 그리기, 게시글 상태 관리
    - 24-1. **객체지향 심화** (별도 페이지): 개념 대응표, 캡슐화·상속 대체·다형성 심화, 연산자/`Drop`, 전략·커맨드 패턴, 트레이트 객체 컴파일 에러
### 5부. 동시성과 실전
25. **동시성**
    - 스레드와 `move` 클로저
    - 메시지 전달: 채널 `mpsc`
    - 공유 상태: `Arc<T>`, `Mutex<T>`
    - `Send`와 `Sync`
26. **비동기 프로그래밍 입문**
    - `async` / `await`와 `Future`
    - Tokio 런타임 사용하기
27. **유용한 크레이트 사용하기**
    - `serde`, `rand`, `clap`, `reqwest`
    - 크레이트 고르는 법과 문서 읽기
28. **워크스페이스와 crates.io 배포**
    - 워크스페이스 구성: 가상 매니페스트, `[workspace.package]`, `[workspace.dependencies]`
    - 경로 의존성과 `version`, `publish = false`
    - 배포 준비: 메타데이터, 문서화, SemVer, `cargo package --list`
    - `cargo login`, `cargo publish --dry-run`, `cargo publish`
    - `cargo yank`, 릴리스 흐름, 소유자와 자동화
29. **실전 프로젝트**
    - 명령줄 도구 만들기 (`clap`)
    - 간단한 웹 서버 만들기 (`axum`)
    - 프로젝트 배포와 릴리스 빌드

### 부록
- A. 키워드 정리
- B. 연산자와 기호
- C. 자주 쓰는 `derive` 트레이트
- D. 컴파일러 오류 메시지 읽는 법
- E. 학습 자료: The Rust Book, Rust by Example, Rustlings, 공식 문서
- F. 용어 사전 (한영 대조)
