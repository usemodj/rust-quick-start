# 부록 F. 용어 사전 (한영 대조)

Rust 문서와 컴파일러 메시지는 영어로 되어 있으므로, 한국어 설명을 읽을 때 대응하는 영어 용어를 알아 두면 검색과 오류 해석이 쉬워집니다. 이 부록은 이 튜토리얼에서 쓰는 핵심 용어를 주제별로 한영 대조합니다.

## 소유권과 메모리

| 한국어 | English | 설명 |
| --- | --- | --- |
| 소유권 | ownership | 값의 소유자는 하나이며 범위를 벗어나면 해제됨 |
| 이동 | move | 소유권이 다른 변수로 넘어감 |
| 빌림 | borrowing | 소유권 없이 참조를 사용 |
| 참조 | reference | `&T`, `&mut T` |
| 라이프타임 | lifetime | 참조가 유효한 범위 |
| 스코프 | scope | 변수가 유효한 코드 범위 |
| 스택 / 힙 | stack / heap | 메모리 영역 |
| 드롭 | drop | 값이 해제될 때 실행되는 정리 |
| 스마트 포인터 | smart pointer | `Box`, `Rc`, `Arc` 등 |
| 역참조 | dereference | `*` 연산 |

## 타입과 트레이트

| 한국어 | English | 설명 |
| --- | --- | --- |
| 구조체 | struct | 필드를 묶은 타입 |
| 열거형 | enum | 여러 변형 중 하나 |
| 트레이트 | trait | 공유 동작의 정의 |
| 제네릭 | generics | 타입 매개변수화 |
| 트레이트 경계 | trait bound | `T: Display` 같은 제약 |
| 트레이트 객체 | trait object | `dyn Trait` |
| 연관 타입 | associated type | 트레이트 안의 타입 자리 |
| 튜플 | tuple | 고정 길이 이질 묶음 |
| 슬라이스 | slice | 연속 요소의 뷰 |
| 문자열 슬라이스 | string slice | `&str` |

## 제어 흐름과 오류

| 한국어 | English | 설명 |
| --- | --- | --- |
| 패턴 매칭 | pattern matching | `match`, `if let` |
| 표현식 / 문 | expression / statement | 값을 내는 코드 / 내지 않는 코드 |
| 클로저 | closure | 환경을 캡처하는 익명 함수 |
| 이터레이터 | iterator | 순차 반복자 |
| 패닉 | panic | 복구 불가능한 오류 |
| 오류 전파 | error propagation | `?` 연산자 |
| 옵션 | Option | 값 있음/없음 |
| 결과 | Result | 성공/실패 |

## 모듈과 도구

| 한국어 | English | 설명 |
| --- | --- | --- |
| 크레이트 | crate | 컴파일 단위, 패키지 |
| 모듈 | module | 코드 구성 단위 |
| 패키지 | package | 크레이트 묶음, `Cargo.toml` |
| 워크스페이스 | workspace | 여러 패키지 묶음 |
| 매크로 | macro | 코드를 생성하는 코드 |
| 속성 | attribute | `#[...]` |
| 의존성 | dependency | 사용하는 외부 크레이트 |

## 동시성과 비동기

| 한국어 | English | 설명 |
| --- | --- | --- |
| 스레드 | thread | OS 실행 단위 |
| 채널 | channel | 스레드 간 메시지 통로 |
| 뮤텍스 | mutex | 상호 배제 락 |
| 데이터 레이스 | data race | 동기화 없는 동시 접근 |
| 비동기 | asynchronous | 기다리는 동안 양보 |
| 퓨처 | future | 나중에 완료될 값 |
| 런타임 | runtime | Future를 실행하는 실행 환경 |
| 실행기 | executor | Future를 poll하는 구성 요소 |

## 용어 사용 팁

- 번역어가 여러 개인 경우(예: 빌림/대여) 검색할 때는 영어 원어를 쓰는 편이 정확합니다.
- 공식 한국어 번역본 The Book의 용어를 기준으로 삼으면 일관성이 좋습니다.
- 코드 안의 타입 이름은 번역하지 않고 `Option`, `Result`처럼 그대로 씁니다.

## 완전한 예제

용어 사전을 간단한 프로그램으로 구현해 한영 양방향 조회를 해 봅니다.

```rust
use std::collections::HashMap;

struct Glossary {
    ko_to_en: HashMap<&'static str, &'static str>,
}

impl Glossary {
    fn new(pairs: &[(&'static str, &'static str)]) -> Self {
        Glossary { ko_to_en: pairs.iter().copied().collect() }
    }

    fn to_english(&self, ko: &str) -> Option<&'static str> {
        self.ko_to_en.get(ko).copied()
    }

    fn to_korean(&self, en: &str) -> Option<&'static str> {
        self.ko_to_en
            .iter()
            .find(|(_, v)| v.eq_ignore_ascii_case(en))
            .map(|(k, _)| *k)
    }
}

fn main() {
    let g = Glossary::new(&[("소유권", "ownership"), ("빌림", "borrowing"), ("크레이트", "crate")]);
    println!("{:?}", g.to_english("소유권"));
    println!("{:?}", g.to_korean("Crate"));
    println!("{:?}", g.to_english("없음"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_up_both_ways() {
        let g = Glossary::new(&[("소유권", "ownership"), ("빌림", "borrowing")]);
        assert_eq!(g.to_english("빌림"), Some("borrowing"));
        assert_eq!(g.to_korean("OWNERSHIP"), Some("소유권"));
    }

    #[test]
    fn missing_is_none() {
        let g = Glossary::new(&[]);
        assert_eq!(g.to_english("x"), None);
        assert_eq!(g.to_korean("x"), None);
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 appendix_glossary.rs -o appendix_glossary.exe
.\appendix_glossary.exe
rustc --edition=2024 --test appendix_glossary.rs -o appendix_glossary_test.exe
.\appendix_glossary_test.exe
```

## 참고 자료

- [The Rust Book 한국어 번역](https://doc.rust-kr.org/)
- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust Reference: 용어집](https://doc.rust-lang.org/reference/glossary.html)
- [Rust 한국 사용자 그룹](https://rust-kr.org/)
