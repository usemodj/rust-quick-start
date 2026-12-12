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

### Vec와 슬라이스의 자주 쓰는 메서드

`&v[1..3]`, `&v[..]`처럼 `Vec`의 일부를 빌린 것이 슬라이스(`&[T]`)이며, 함수 매개변수는 `&Vec<T>`보다 `&[T]`를 받는 것이 범용적이다.

| 메서드 | 설명 |
| --- | --- |
| `sort()`, `sort_by_key(f)`, `sort_by(f)` | 정렬. `f64`는 `Ord`가 아니므로 `sort_by(\|a, b\| a.partial_cmp(b).unwrap())` |
| `dedup()` | **연속된** 중복만 제거하므로 먼저 `sort()`한다 |
| `retain(f)` | 조건이 참인 요소만 남긴다 |
| `drain(range)` | 범위의 요소를 꺼내며 제거하고 이터레이터를 돌려준다 |
| `contains(&x)`, `position(f)` | 존재 여부, 첫 위치 |
| `binary_search(&x)` | 정렬된 슬라이스에서 `Ok(위치)` 또는 `Err(삽입 위치)` |
| `windows(n)`, `chunks(n)` | 겹치는 구간, 겹치지 않는 구간으로 순회 |
| `split_at(i)`, `first()`, `last()` | 분할, 처음·마지막 요소 |
| `swap(i, j)`, `reverse()` | 교환, 뒤집기 |
| `capacity()`, `reserve(n)` | 확보한 용량 조회, 미리 확보 |

요소 수를 대략 알면 `Vec::with_capacity(n)`으로 재할당 횟수를 줄일 수 있다. `len()`은 담긴 개수, `capacity()`는 재할당 없이 담을 수 있는 개수이다.

### 열거형으로 여러 타입을 한 Vec에 담기

`Vec<T>`는 요소가 모두 같은 타입 `T`여야 한다. 서로 다른 타입을 섞고 싶다면 각 타입을 variant로 가진 `enum`을 정의하고 `Vec<Enum>`을 쓴다. 열거형은 컴파일 시점에 가능한 경우가 모두 정해지므로, `match`가 빠뜨린 variant를 컴파일러가 알려 준다.

```rust
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Cell {
    Int(i64),
    Float(f64),
    Text(String),
    Flag(bool),
    Empty,
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Cell::Int(n) => write!(f, "{n}"),
            Cell::Float(x) => write!(f, "{x:.2}"),
            Cell::Text(s) => write!(f, "\"{s}\""),
            Cell::Flag(b) => write!(f, "{b}"),
            Cell::Empty => write!(f, "-"),
        }
    }
}

fn sum_numbers(row: &[Cell]) -> f64 {
    row.iter()
        .map(|c| match c {
            Cell::Int(n) => *n as f64,
            Cell::Float(x) => *x,
            _ => 0.0,
        })
        .sum()
}

fn main() {
    let row = vec![
        Cell::Int(3),
        Cell::Float(2.5),
        Cell::Text(String::from("hello")),
        Cell::Flag(true),
        Cell::Empty,
    ];

    for cell in &row {
        println!("{cell}");
    }
    println!("숫자 합계 = {}", sum_numbers(&row));

    // if let으로 특정 variant만 꺼내기
    let texts: Vec<&String> = row
        .iter()
        .filter_map(|c| if let Cell::Text(s) = c { Some(s) } else { None })
        .collect();
    println!("{texts:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_only_numbers() {
        let row = [Cell::Int(1), Cell::Float(0.5), Cell::Text("x".into())];
        assert_eq!(sum_numbers(&row), 1.5);
    }

    #[test]
    fn display_formats() {
        assert_eq!(Cell::Float(1.0).to_string(), "1.00");
        assert_eq!(Cell::Empty.to_string(), "-");
    }
}
```

```text
3
2.50
"hello"
true
-
숫자 합계 = 5.5
["hello"]
```

- 열거형의 크기는 가장 큰 variant에 맞춰지므로, 한 variant만 매우 크면 `Box`로 감싸 크기를 줄인다.
- 가능한 타입을 미리 알 수 없고 사용자가 확장해야 한다면 `Vec<Box<dyn Trait>>`(트레이트 객체)를 쓴다. 타입이 고정되어 있으면 열거형이 더 빠르고 `match`로 처리하기 쉽다.

## String과 UTF-8

`String`은 UTF-8 바이트의 `Vec<u8>` 래퍼입니다. 그래서 `s[0]` 같은 정수 인덱싱은 허용되지 않습니다. 글자 단위는 `chars()`, 바이트 단위는 `bytes()`로 순회합니다. 합치기는 `+`, `push_str`, `format!`을 씁니다. `+`는 왼쪽 `String`의 소유권을 가져가므로 `format!`이 더 편할 때가 많습니다.

### String과 &str의 자주 쓰는 메서드

| 메서드 | 설명 |
| --- | --- |
| `len()`, `chars().count()` | 바이트 수, 글자 수. `"안녕".len()`은 6이다 |
| `push(c)`, `push_str(s)`, `insert(i, c)` | 글자·문자열 추가, 바이트 위치에 삽입 |
| `trim()`, `trim_start()`, `trim_end()` | 공백 제거 (`&str`을 돌려준다) |
| `split(p)`, `split_whitespace()`, `split_once(p)`, `lines()` | 분리. `split_once`는 첫 구분자 기준 `Option<(&str, &str)>` |
| `starts_with(p)`, `ends_with(p)`, `contains(p)`, `find(p)` | 검색. `find`는 바이트 위치를 `Option`으로 돌려준다 |
| `replace(from, to)`, `to_uppercase()`, `to_lowercase()` | 새 `String`을 만들어 돌려준다 |
| `parse::<T>()` | 문자열을 숫자 등으로 변환하며 `Result`를 돌려준다 |
| `get(a..b)` | 범위가 글자 경계가 아니면 `None` (`&s[a..b]`는 panic) |
| `char_indices()`, `bytes()` | (바이트 위치, 글자) 순회, 바이트 순회 |

함수 매개변수는 `&String`보다 `&str`을 받는 것이 범용적이다. `&String`은 자동으로 `&str`로 변환(deref coercion)된다.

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

- `entry(k).and_modify(|v| ...).or_insert(초기값)`: 있으면 수정하고 없으면 삽입한다.
- `entry(k).or_default()`, `or_insert_with(f)`: 기본값이나 클로저로 값을 만든다. 비싼 값은 `or_insert_with`로 필요할 때만 만든다.
- `get_mut(&k)`는 `Option<&mut V>`를 돌려주어 값을 제자리에서 수정한다.
- `HashMap::from([(k, v), ...])`나 `iter.collect::<HashMap<_, _>>()`로 한 번에 만든다. `keys`와 `zip`을 결합해 두 목록을 맵으로 합칠 수도 있다.
- 조회는 `&str`로도 가능하다. `HashMap<String, V>`에서 `map.get("key")`처럼 `String`을 새로 만들지 않아도 된다.

## 그 밖의 컬렉션

| 타입 | 쓰임 | 주요 메서드 |
| --- | --- | --- |
| `HashSet<T>` | 중복 제거, 포함 여부 검사 | `insert`, `contains`, `union`, `intersection`, `difference` |
| `BTreeMap<K, V>` / `BTreeSet<T>` | 키 순서 유지, 범위 조회 | `range(a..b)`, `first_key_value`, `last_key_value` |
| `VecDeque<T>` | 큐, 양끝 삽입·삭제 | `push_back`, `push_front`, `pop_front`, `pop_back` |
| `BinaryHeap<T>` | 우선순위 큐 (최대 힙) | `push`, `pop`, `peek`. 최소 힙은 `Reverse(x)`로 감싼다 |

집합 연산은 이터레이터를 돌려주므로 `collect`로 모은다. `HashSet` 결과는 순서가 없으니 필요하면 정렬한다.

## 컬렉션 선택 가이드

| 하고 싶은 일 | 선택 |
| --- | --- |
| 순서대로 담고 인덱스로 접근 | `Vec<T>` |
| 키로 값을 찾는다 | `HashMap<K, V>` |
| 키를 정렬된 순서로 순회하거나 범위로 찾는다 | `BTreeMap<K, V>` |
| 중복을 걸러내거나 포함 여부만 본다 | `HashSet<T>` |
| 앞에서 꺼내는 대기열 | `VecDeque<T>` |
| 가장 큰(작은) 값을 계속 꺼낸다 | `BinaryHeap<T>` |

## 소유권과 컬렉션

- 컬렉션에 값을 넣으면 `String` 같은 소유 타입은 **이동**한다. 원래 변수가 필요하면 `clone()`하거나 `&str`, `&T` 참조를 담는다.
- 참조를 담은 컬렉션(`Vec<&str>`)은 원본 데이터보다 오래 살 수 없다.
- `v[0]`로 소유 타입을 꺼내 이동할 수는 없다. `&v[0]`로 빌리거나 `v.remove(0)`, `v.swap_remove(i)`, `std::mem::take(&mut v[0])`로 꺼낸다.
- `for x in v`는 `v`를 소비하고, `for x in &v`는 빌린다. 이후에도 `v`를 쓰려면 `&v`를 순회한다.

## 흔한 함정

- `HashMap` 순회 순서는 실행마다 다를 수 있다. 출력이나 테스트에서 순서에 의존하지 않는다. 순서가 필요하면 `BTreeMap`을 쓴다.
- 부동소수점(`f64`)은 `Eq`/`Hash`가 아니라 맵 키로 쓸 수 없다.
- `v[10]` 접근 패닉을 피하려면 `get`을 쓴다.
- 반복 중 `v.push`처럼 같은 컬렉션을 수정할 수 없다. 변경분을 모았다가 반복 후 적용한다.
- 문자열을 바이트 인덱스로 자르면 멀티바이트 문자 경계에서 패닉이 난다.
- `dedup()`은 연속된 중복만 지우므로 정렬하지 않은 `Vec`에서는 중복이 남는다.
- `BinaryHeap`을 `iter()`나 `{:?}`로 출력하면 정렬된 순서가 아니다. 순서대로 꺼내려면 `pop`을 반복한다.
- `HashMap`에서 `map[&k]`는 키가 없으면 패닉이다. 없을 수 있으면 `get`을 쓴다.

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

## String 활용 예제

공백 정리, 유니코드 대소문자 변환, 글자 단위 자르기, 단어 세기, 파싱을 한 번에 다룬다. 바이트 경계에서 자르면 panic이 나는 것도 테스트로 확인한다.

```rust
use std::collections::HashMap;

/// 앞뒤 공백을 지우고 연속 공백을 하나로 줄인다.
fn normalize(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 단어의 첫 글자를 대문자로 바꾼다. (char 단위로 처리)
fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// 앞쪽 `n`글자만 남긴다. 바이트가 아닌 글자 기준이라 한글도 안전하다.
fn truncate_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn is_palindrome(s: &str) -> bool {
    let cleaned: Vec<char> = s
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    cleaned.iter().eq(cleaned.iter().rev())
}

fn word_count(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for w in text.split_whitespace() {
        *map.entry(w.to_lowercase()).or_insert(0) += 1;
    }
    map
}

/// "key=value; key2=value2" 형태를 파싱한다. 형식이 틀리면 None.
fn parse_pairs(s: &str) -> Option<Vec<(String, String)>> {
    s.split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=')?;
            Some((k.trim().to_string(), v.trim().to_string()))
        })
        .collect()
}

fn main() {
    let mut s = String::from("Hello");
    s.push(',');
    s.push_str(" 세계");
    s.insert(0, '>');
    println!("{s} (바이트 {}, 글자 {})", s.len(), s.chars().count());

    println!("{:?}", normalize("  a   b \t c\n"));
    println!("{}", capitalize("éclair"));
    println!("{}", truncate_chars("안녕하세요 반갑습니다", 5));
    println!("{}", is_palindrome("A man, a plan, a canal: Panama"));

    let text = "the cat and The dog and the bird";
    let counts = word_count(text);
    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{sorted:?}");

    println!("{:?}", parse_pairs("a=1; b = 2;"));
    println!("{:?}", parse_pairs("a=1; oops"));

    let csv = "10,20,x,40";
    let nums: Vec<Result<i32, _>> = csv.split(',').map(str::parse::<i32>).collect();
    let ok: Vec<i32> = nums.iter().filter_map(|r| r.as_ref().ok()).copied().collect();
    println!("{ok:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn len_is_bytes_not_chars() {
        let s = "안녕";
        assert_eq!(s.len(), 6);
        assert_eq!(s.chars().count(), 2);
    }

    #[test]
    fn normalize_collapses_whitespace() {
        assert_eq!(normalize("  a   b \t c\n"), "a b c");
        assert_eq!(normalize("   "), "");
    }

    #[test]
    fn capitalize_handles_unicode_and_empty() {
        assert_eq!(capitalize("rust"), "Rust");
        assert_eq!(capitalize("éclair"), "Éclair");
        assert_eq!(capitalize(""), "");
    }

    #[test]
    fn truncate_is_char_safe() {
        assert_eq!(truncate_chars("안녕하세요", 2), "안녕");
        assert_eq!(truncate_chars("ab", 10), "ab");
    }

    #[test]
    fn palindrome_ignores_case_and_punctuation() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
        assert!(!is_palindrome("Rust"));
    }

    #[test]
    fn counts_words_case_insensitively() {
        let c = word_count("The the THE cat");
        assert_eq!(c["the"], 3);
        assert_eq!(c["cat"], 1);
    }

    #[test]
    fn parse_pairs_valid_and_invalid() {
        assert_eq!(
            parse_pairs("a=1; b = 2;"),
            Some(vec![("a".into(), "1".into()), ("b".into(), "2".into())])
        );
        assert_eq!(parse_pairs("a=1; oops"), None);
    }

    #[test]
    #[should_panic]
    fn slicing_inside_a_char_panics() {
        let s = String::from("한");
        let _ = &s[0..1];
    }
}
```

```text
>Hello, 세계 (바이트 14, 글자 10)
"a b c"
Éclair
안녕하세요
true
[("the", 3), ("and", 2), ("bird", 1), ("cat", 1), ("dog", 1)]
Some([("a", "1"), ("b", "2")])
None
[10, 20, 40]
```

## Vec 메서드 활용 예제

```rust
fn main() {
    let mut v = vec![5, 3, 8, 3, 1, 8, 9];
    v.sort();
    v.dedup(); // 정렬 후 중복 제거
    println!("{v:?}"); // [1, 3, 5, 8, 9]

    v.retain(|&x| x != 5);
    println!("{v:?}"); // [1, 3, 8, 9]

    let drained: Vec<i32> = v.drain(..2).collect();
    println!("{drained:?} / {v:?}"); // [1, 3] / [8, 9]

    let mut people = vec![("철수", 30), ("영희", 25), ("민수", 35)];
    people.sort_by_key(|&(_, age)| age);
    println!("{people:?}");
    people.sort_by(|a, b| b.1.cmp(&a.1)); // 나이 내림차순
    println!("{:?}", people[0]);

    let nums = [1, 2, 3, 4, 5, 6];
    let sums: Vec<i32> = nums.windows(3).map(|w| w.iter().sum()).collect();
    println!("{sums:?}"); // [6, 9, 12, 15]
    for c in nums.chunks(4) {
        println!("{c:?}"); // [1, 2, 3, 4], [5, 6]
    }
    println!("{:?} {:?}", nums.binary_search(&4), nums.binary_search(&10));
    println!("{:?}", nums.iter().position(|&x| x == 5));
    let (left, right) = nums.split_at(2);
    println!("{left:?} {right:?}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn dedup_needs_sorting() {
        let mut v = vec![1, 2, 1];
        v.dedup();
        assert_eq!(v, vec![1, 2, 1]); // 연속이 아니므로 그대로
        v.sort();
        v.dedup();
        assert_eq!(v, vec![1, 2]);
    }

    #[test]
    fn binary_search_reports_insert_position() {
        let v = [1, 3, 5];
        assert_eq!(v.binary_search(&3), Ok(1));
        assert_eq!(v.binary_search(&4), Err(2));
    }
}
```

## HashMap과 다양한 컬렉션 예제

```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};

fn main() {
    // HashMap: 배열로 만들고, and_modify와 get_mut으로 갱신
    let mut stock = HashMap::from([("사과", 3), ("배", 5)]);
    stock.entry("사과").and_modify(|n| *n += 10).or_insert(1);
    stock.entry("귤").and_modify(|n| *n += 10).or_insert(1);
    if let Some(n) = stock.get_mut("배") {
        *n -= 2;
    }
    let mut items: Vec<_> = stock.iter().collect();
    items.sort();
    println!("{items:?}"); // [("귤", 1), ("배", 3), ("사과", 13)]

    // 두 배열을 zip해서 맵으로
    let table: HashMap<&str, i32> = ["a", "b", "c"].into_iter().zip([90, 80, 70]).collect();
    println!("b = {}", table["b"]);

    // HashSet: 집합 연산
    let a: HashSet<i32> = [1, 2, 3, 4].into();
    let b: HashSet<i32> = [3, 4, 5].into();
    let mut inter: Vec<_> = a.intersection(&b).copied().collect();
    let mut union: Vec<_> = a.union(&b).copied().collect();
    let mut diff: Vec<_> = a.difference(&b).copied().collect();
    inter.sort();
    union.sort();
    diff.sort();
    println!("{inter:?} {union:?} {diff:?}"); // [3, 4] [1, 2, 3, 4, 5] [1, 2]

    // BTreeMap: 정렬 유지와 범위 조회
    let grades = BTreeMap::from([(60, "D"), (70, "C"), (80, "B"), (90, "A")]);
    for (score, grade) in grades.range(70..90) {
        println!("{score} -> {grade}"); // 70 -> C, 80 -> B
    }
    println!("{:?}", grades.first_key_value());

    // VecDeque: 큐
    let mut q = VecDeque::new();
    q.push_back(1);
    q.push_back(2);
    q.push_front(0);
    let first = q.pop_front();
    println!("{first:?} {q:?}"); // Some(0) [1, 2]

    // BinaryHeap: 최대 힙과 Reverse로 만든 최소 힙
    let mut max_heap = BinaryHeap::from([3, 9, 1]);
    println!("{:?}", max_heap.pop()); // Some(9)
    let mut min_heap = BinaryHeap::new();
    for x in [3, 9, 1] {
        min_heap.push(Reverse(x));
    }
    if let Some(Reverse(x)) = min_heap.pop() {
        println!("최솟값 = {x}"); // 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn and_modify_updates_or_inserts() {
        let mut m: HashMap<&str, i32> = HashMap::new();
        m.entry("a").and_modify(|n| *n += 1).or_insert(10);
        m.entry("a").and_modify(|n| *n += 1).or_insert(10);
        assert_eq!(m["a"], 11);
    }

    #[test]
    fn min_heap_pops_smallest() {
        let mut h = BinaryHeap::new();
        h.push(Reverse(5));
        h.push(Reverse(2));
        assert_eq!(h.pop(), Some(Reverse(2)));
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
