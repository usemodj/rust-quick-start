# 컬렉션

컬렉션(collection)은 여러 값을 담는 표준 라이브러리 자료구조로, 데이터를 힙에 저장하므로 크기가 런타임에 늘고 줄 수 있습니다. 가장 자주 쓰는 `Vec<T>`, `String`, `HashMap<K, V>`를 중심으로 생성, 접근, 순회, 소유권과의 상호작용을 설명합니다.

## 주요 컬렉션 비교

| 타입 | 특징 | 접근/삽입 |
| --- | --- | --- |
| `Vec<T>` | 연속된 가변 배열 | 인덱스 O(1), 끝 삽입 상각 O(1) |
| `VecDeque<T>` | 양끝 삽입·삭제가 빠른 큐 | 양끝 O(1) |
| `String` | UTF-8 가변 문자열 | 바이트 기준 |
| `HashMap<K, V>` | 해시 기반 키-값 | 평균 O(1), 순서 없음 |
| `BTreeMap<K, V>` | 키 정렬 유지 | O(log n) |
| `HashSet<T>` | 중복 없는 집합 | 평균 O(1) |

특별한 이유가 없으면 순차 데이터는 `Vec`, 키로 찾는 데이터는 `HashMap`으로 시작하는 것이 좋습니다.

## Vec<T>

- `Vec::new()`, `vec![1, 2, 3]`, `Vec::with_capacity(n)`으로 만든다.
- `push`, `pop`, `insert`, `remove`, `extend`, `truncate`, `clear`로 수정한다.
- `v[i]`는 범위 밖이면 패닉이고, `v.get(i)`는 `Option`을 돌려준다.
- `for x in &v`는 읽기, `for x in &mut v`는 수정, `for x in v`는 소유권을 가져간다.
- 참조를 쥔 채 `push`하면 재할당으로 참조가 무효화되므로 빌림 검사기가 막는다.
- 서로 다른 타입을 한 `Vec`에 담고 싶으면 열거형이나 `Box<dyn Trait>`을 쓴다.

## String과 UTF-8

`String`은 UTF-8 바이트의 `Vec<u8>` 래퍼입니다. 그래서 `s[0]` 같은 정수 인덱싱은 허용되지 않습니다. 글자 단위는 `chars()`, 바이트 단위는 `bytes()`로 순회합니다. 합치기는 `+`, `push_str`, `format!`을 씁니다. `+`는 왼쪽 `String`의 소유권을 가져가므로 `format!`이 더 편할 때가 많습니다.

## HashMap<K, V>

`use std::collections::HashMap;`로 가져옵니다. 키는 `Eq + Hash`여야 합니다.

| 메서드 | 설명 |
| --- | --- |
| `insert(k, v)` | 삽입. 기존 값이 있으면 `Some(old)` 반환 |
| `get(&k)` | `Option<&V>` |
| `contains_key(&k)` | 키 존재 여부 |
| `remove(&k)` | 제거 |
| `entry(k).or_insert(v)` | 없을 때만 삽입 후 `&mut V` 반환 |
| `iter`, `keys`, `values` | 순회 (순서 비결정적) |

`entry` API는 "없으면 삽입, 있으면 갱신" 패턴에 가장 관용적입니다. 값을 삽입하면 `String` 같은 소유 타입은 맵으로 이동합니다.

## 흔한 함정

- `HashMap` 순회 순서는 실행마다 다를 수 있다. 출력이나 테스트에서 순서에 의존하지 않는다. 순서가 필요하면 `BTreeMap`을 쓴다.
- 부동소수점(`f64`)은 `Eq`/`Hash`가 아니라 맵 키로 쓸 수 없다.
- `v[10]` 접근 패닉을 피하려면 `get`을 쓴다.
- 반복 중 `v.push`처럼 같은 컬렉션을 수정할 수 없다. 변경분을 모았다가 반복 후 적용한다.
- 문자열을 바이트 인덱스로 자르면 멀티바이트 문자 경계에서 패닉이 난다.

## 완전한 예제

```rust
use std::collections::HashMap;

fn word_count(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        *map.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    map
}

fn average(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        None
    } else {
        Some(v.iter().sum::<f64>() / v.len() as f64)
    }
}

fn main() {
    let counts = word_count("the quick brown fox jumps over the lazy dog The end");
    let mut keys: Vec<_> = counts.iter().collect();
    keys.sort();
    for (word, n) in keys {
        println!("{word}: {n}");
    }
    println!("평균 = {:?}", average(&[1.0, 2.0, 4.5]));
    println!("빈 평균 = {:?}", average(&[]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_case_insensitive() {
        let m = word_count("a A b");
        assert_eq!(m["a"], 2);
        assert_eq!(m["b"], 1);
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn average_handles_empty() {
        assert_eq!(average(&[]), None);
        assert_eq!(average(&[2.0, 4.0]), Some(3.0));
    }
}
```

## Vec와 문자열 조작 예제

```rust
use std::collections::{BTreeMap, HashSet};

fn dedup_sorted(v: &[i32]) -> Vec<i32> {
    let set: HashSet<i32> = v.iter().copied().collect();
    let mut out: Vec<i32> = set.into_iter().collect();
    out.sort();
    out
}

fn group_by_len(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    let mut map: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for w in words {
        map.entry(w.chars().count()).or_default().push(w.to_string());
    }
    map
}

fn main() {
    let mut v = vec![3, 1, 3, 2, 1];
    v.push(9);
    println!("{:?}", dedup_sorted(&v));

    let squares: Vec<i32> = v.iter().map(|x| x * x).collect();
    println!("{squares:?}");

    let groups = group_by_len(&["가나", "다", "라마", "abc"]);
    for (len, words) in &groups {
        println!("{len}: {words:?}");
    }

    let s = format!("{}-{}", "hello", "world");
    println!("{s}, 글자 수 = {}", s.chars().count());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedup_removes_duplicates() {
        assert_eq!(dedup_sorted(&[3, 1, 3, 2, 1]), vec![1, 2, 3]);
    }

    #[test]
    fn group_counts_chars_not_bytes() {
        let g = group_by_len(&["가나", "다", "라마"]);
        assert_eq!(g[&2], vec!["가나", "라마"]);
        assert_eq!(g[&1], vec!["다"]);
    }

    #[test]
    fn get_is_safe_indexing() {
        let v = vec![1, 2, 3];
        assert_eq!(v.get(1), Some(&2));
        assert_eq!(v.get(7), None);
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 collections.rs
.\collections.exe
rustc --edition=2024 --test collections.rs
.\collections.exe
```

## 참고 자료

- [The Rust Book - Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [Rust By Example - Vectors](https://doc.rust-lang.org/rust-by-example/std/vec.html)
- [Rust By Example - HashMap](https://doc.rust-lang.org/rust-by-example/std/hash.html)
- [std::collections](https://doc.rust-lang.org/std/collections/index.html)
