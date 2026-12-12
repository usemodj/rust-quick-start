# 부록 C. 자주 쓰는 derive 트레이트

`#[derive(...)]` 속성은 구조체와 열거형에 트레이트 구현을 자동으로 생성합니다. 필드가 모두 해당 트레이트를 구현하고 있다면 한 줄로 비교, 복제, 출력, 해시, 기본값을 얻을 수 있습니다. 이 부록은 표준 라이브러리가 제공하는 derive 가능한 트레이트를 정리합니다.

## derive 가능한 표준 트레이트

| 트레이트 | 제공하는 기능 | 조건 |
| --- | --- | --- |
| `Debug` | `{:?}` 출력 | 모든 필드가 `Debug` |
| `Clone` | `.clone()` 깊은 복제 | 모든 필드가 `Clone` |
| `Copy` | 대입 시 비트 복사 | `Clone`도 필요, 모든 필드가 `Copy` |
| `PartialEq` | `==`, `!=` | 모든 필드가 `PartialEq` |
| `Eq` | 반사성이 보장된 동등성 | `PartialEq` 필요, `f64`는 불가 |
| `PartialOrd` | `<`, `>` 등 | `PartialEq` 필요 |
| `Ord` | 전순서, `sort()`, `max()` | `Eq`, `PartialOrd` 필요 |
| `Hash` | `HashMap` 키로 사용 | 모든 필드가 `Hash` |
| `Default` | `T::default()` | 모든 필드가 `Default` |

## 동작 규칙

- 구조체의 `PartialOrd`/`Ord`는 필드를 **선언 순서대로** 사전식 비교합니다.
- 열거형은 **변형 선언 순서**가 먼저 비교 기준이 됩니다.
- `Eq`와 `Hash`를 함께 쓸 때 `a == b`이면 해시도 같아야 합니다. derive하면 자동으로 보장됩니다.
- `Copy` 타입은 `String`, `Vec` 같은 힙 소유 필드를 가질 수 없습니다.
- 열거형에 `Default`를 derive하려면 `#[default]` 속성으로 기본 변형을 지정합니다.
- 제네릭 타입은 `T`에 대한 경계가 자동으로 붙습니다. 예: `Clone for Wrapper<T> where T: Clone`.

## 생태계의 derive

`serde`의 `Serialize`, `Deserialize`, `thiserror`의 `Error`, `clap`의 `Parser` 등은 외부 크레이트가 제공하는 derive 매크로입니다.

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
thiserror = "2"
```

## 완전한 예제

여러 derive를 조합해서 쓰는 프로그램입니다.

```rust
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
enum Level {
    #[default]
    Low,
    Mid,
    High,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Task {
    level: Level,
    name: String,
}

fn main() {
    let t = Task::default();
    println!("{t:?}");

    let mut tasks = vec![
        Task { level: Level::High, name: "b".into() },
        Task { level: Level::Low, name: "z".into() },
        Task { level: Level::High, name: "a".into() },
    ];
    tasks.sort();
    println!("{tasks:?}");

    let mut count: HashMap<Level, usize> = HashMap::new();
    for t in &tasks {
        *count.entry(t.level).or_default() += 1;
    }
    println!("{}", count[&Level::High]);
    let uniq: HashSet<_> = tasks.iter().cloned().collect();
    println!("{}", uniq.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_order() {
        assert_eq!(Level::default(), Level::Low);
        assert!(Level::Low < Level::High);
        let a = Task { level: Level::Mid, name: "x".into() };
        let b = Task { level: Level::Mid, name: "y".into() };
        assert!(a < b);
        assert_eq!(a.clone(), a);
    }

    #[test]
    fn hashing_works() {
        let mut s = HashSet::new();
        s.insert(Level::Mid);
        s.insert(Level::Mid);
        assert_eq!(s.len(), 1);
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 appendix_derive.rs -o appendix_derive.exe
.\appendix_derive.exe
rustc --edition=2024 --test appendix_derive.rs -o appendix_derive_test.exe
.\appendix_derive_test.exe
```

## 참고 자료

- [The Rust Book: Appendix C 파생 가능 트레이트](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html)
- [Rust Reference: derive](https://doc.rust-lang.org/reference/attributes/derive.html)
- [Rust by Example: Derive](https://doc.rust-lang.org/rust-by-example/trait/derive.html)
- [std::default::Default](https://doc.rust-lang.org/std/default/trait.Default.html)
