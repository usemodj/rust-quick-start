# 부록 E. 학습 자료

Rust는 공식 학습 자료가 매우 충실한 언어입니다. 이 부록은 어떤 자료를 어떤 순서로 보면 좋은지, 그리고 막혔을 때 어디에서 답을 찾는지 정리합니다. 읽기만 하지 말고 직접 코드를 쳐 보는 것이 가장 빠른 학습법입니다.

## 공식 자료

| 자료 | 특징 | 추천 시점 |
| --- | --- | --- |
| The Rust Programming Language (The Book) | 언어 전반을 차례로 설명하는 공식 입문서 | 처음부터 |
| Rust by Example | 짧은 예제 중심, 실행 가능 | 개념을 코드로 확인할 때 |
| Rustlings | 컴파일 오류를 고치는 작은 연습 문제 | Book과 병행 |
| 표준 라이브러리 문서 | `std`의 모든 타입과 메서드 | 항상 |
| Cargo Book | 빌드·의존성·워크스페이스 | 프로젝트를 만들 때 |
| Rust Reference | 언어 명세 | 정확한 규칙이 궁금할 때 |
| Rustonomicon | `unsafe`와 저수준 | 고급 단계 |
| Async Book | 비동기 프로그래밍 | 네트워크 서버를 만들 때 |

## 추천 학습 순서

- The Book의 1~10장을 읽으며 Rustlings의 같은 주제 문제를 풉니다.
- 작은 CLI 프로그램을 하나 만듭니다(단어 세기, 할 일 목록 등).
- 표준 라이브러리 문서를 검색하는 습관을 들입니다.
- Rust by Example로 모르는 문법을 보충합니다.
- 관심 분야(웹, 임베디드, 게임, 데이터)의 크레이트 문서와 예제를 읽습니다.
- 다른 사람의 코드를 읽고 `cargo clippy`의 조언을 따라 가며 관용구를 익힙니다.

## 도구 사용 요령

- `rustup doc --open`을 실행하면 공식 문서 전체가 오프라인으로 열립니다.
- `cargo doc --open`은 내 프로젝트의 문서를 만듭니다.
- Rust Playground에서 설치 없이 코드를 실행하고 링크로 공유할 수 있습니다.
- `cargo clippy`와 `cargo fmt`는 스타일과 흔한 실수를 잡아 줍니다.

## 커뮤니티

- 공식 사용자 포럼과 Rust 한국 사용자 그룹에서 질문할 수 있습니다.
- 질문할 때는 최소 재현 코드와 전체 오류 메시지를 함께 올리세요.
- This Week in Rust 뉴스레터로 최신 소식을 받아 볼 수 있습니다.

## 완전한 예제

학습 진도를 관리하는 작은 프로그램입니다. 자료와 완료 여부를 구조체로 표현하고 진행률을 계산합니다.

```rust
#[derive(Debug)]
struct Resource {
    name: &'static str,
    url: &'static str,
    done: bool,
}

fn progress(items: &[Resource]) -> f64 {
    if items.is_empty() {
        return 0.0;
    }
    let done = items.iter().filter(|r| r.done).count();
    done as f64 / items.len() as f64 * 100.0
}

fn next_todo(items: &[Resource]) -> Option<&Resource> {
    items.iter().find(|r| !r.done)
}

fn main() {
    let items = [
        Resource { name: "The Book", url: "https://doc.rust-lang.org/book/", done: true },
        Resource { name: "Rustlings", url: "https://github.com/rust-lang/rustlings", done: false },
        Resource { name: "Rust by Example", url: "https://doc.rust-lang.org/rust-by-example/", done: false },
    ];
    println!("진행률: {:.1}%", progress(&items));
    if let Some(r) = next_todo(&items) {
        println!("다음: {} ({})", r.name, r.url);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(flags: &[bool]) -> Vec<Resource> {
        flags
            .iter()
            .map(|&done| Resource { name: "n", url: "u", done })
            .collect()
    }

    #[test]
    fn computes_progress() {
        assert_eq!(progress(&sample(&[true, false])), 50.0);
        assert_eq!(progress(&sample(&[])), 0.0);
    }

    #[test]
    fn finds_next() {
        let s = sample(&[true, false, false]);
        assert!(std::ptr::eq(next_todo(&s).unwrap(), &s[1]));
        assert!(next_todo(&sample(&[true])).is_none());
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 appendix_resources.rs -o appendix_resources.exe
.\appendix_resources.exe
rustc --edition=2024 --test appendix_resources.rs -o appendix_resources_test.exe
.\appendix_resources_test.exe
rustup doc --open
cargo install rustlings
```

## 참고 자료

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings)
- [표준 라이브러리 문서](https://doc.rust-lang.org/std/)
- [Rust Playground](https://play.rust-lang.org/)
- [This Week in Rust](https://this-week-in-rust.org/)
