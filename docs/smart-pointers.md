# 스마트 포인터

스마트 포인터는 **포인터처럼 동작하면서 추가 메타데이터와 기능을 가진 데이터 구조**입니다. 보통 구조체로 구현되며 `Deref`와 `Drop` 트레이트를 구현합니다. 일반 참조(`&T`)는 데이터를 빌리기만 하지만, 스마트 포인터는 데이터를 **소유**하는 경우가 많습니다. 이 장에서는 `Box<T>`, `Rc<T>`, `RefCell<T>`와 내부 가변성, `Drop`과 자원 해제, 순환 참조와 `Weak<T>`를 배웁니다.

## 스마트 포인터 한눈에 보기

| 타입 | 소유자 수 | 검사 시점 | 용도 |
| --- | --- | --- | --- |
| `Box<T>` | 1 | 컴파일 | 힙 할당, 재귀 타입, 트레이트 객체 |
| `Rc<T>` | 여러 명(단일 스레드) | 컴파일(불변 공유) | 공유 소유권 |
| `RefCell<T>` | 1 | **런타임** | 내부 가변성 |
| `Weak<T>` | 소유권 없음 | 런타임(`upgrade`) | 순환 참조 방지, 부모 링크 |

## Box<T>

`Box<T>`는 값을 **힙에 저장**하고 스택에는 포인터만 둡니다. 다음 상황에서 씁니다.

- 컴파일 시 크기를 알 수 없는 타입(재귀 타입 `enum List { Cons(i32, Box<List>), Nil }`)
- 큰 데이터를 복사 없이 이동하고 싶을 때
- 구체 타입 대신 `Box<dyn Trait>` 트레이트 객체가 필요할 때

`Box<T>`는 `Deref`를 구현하므로 `*b`로 값을 꺼내고, 함수 인자에서는 **역참조 강제 변환**으로 `&Box<String>`이 `&str`로 자동 변환됩니다.

## Deref 트레이트로 스마트 포인터를 참조자처럼 다루기

`Deref` 트레이트를 구현하면 `*` 역참조 연산자의 동작을 직접 정할 수 있습니다. 덕분에 스마트 포인터를 **일반 참조(`&T`)처럼** 쓸 수 있고, 참조를 받도록 작성된 코드를 그대로 재사용할 수 있습니다.

### 참조자와 `*` 연산자

일반 참조는 값을 가리키는 포인터이며 `*`로 가리키는 값을 꺼냅니다. `Box<T>`도 같은 방식으로 동작합니다.

```rust,ignore
let x = 5;
let r = &x;
let b = Box::new(x);
assert_eq!(5, *r);
assert_eq!(5, *b);
```

`assert_eq!(5, r)`처럼 `*` 없이 비교하면 `{integer}`와 `&{integer}`는 서로 다른 타입이라 컴파일되지 않습니다.

### Deref 구현하기

직접 만든 `MyBox<T>`로 원리를 확인해 봅니다. `Deref`의 연관 타입 `Target`은 역참조 결과 타입이고, `deref`는 **내부 값에 대한 참조**를 돌려줍니다.

```rust,ignore
use std::ops::Deref;

struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}
```

`*y`라고 쓰면 러스트는 내부적으로 `*(y.deref())`로 바꿔 실행합니다. `deref`가 값 자체가 아니라 **참조**를 반환하는 이유는 소유권을 이동시키지 않기 위해서입니다. 그 참조에 `*`를 한 번 더 적용해 값을 얻습니다. 이 `*`는 일반 참조에 대한 역참조이므로 무한히 반복되지 않습니다.

### 역참조 강제 변환 (Deref Coercion)

함수나 메서드 인자에서 `&U`가 필요한데 `&T`를 넘기고 `T: Deref<Target = U>`이면, 컴파일러가 `deref`를 **필요한 만큼 자동 호출**해 타입을 맞춥니다.

```text
&MyBox<String>  ──deref──►  &String  ──deref──►  &str
```

`hello(&m)`이 `hello(name: &str)`에서 동작하는 이유입니다. 강제 변환이 없다면 `hello(&(*m)[..])`처럼 써야 합니다. 변환은 **컴파일 시점**에 결정되므로 런타임 비용이 없습니다.

### 가변 참조와 DerefMut

| 변환 | 필요한 조건 |
| --- | --- |
| `&T` → `&U` | `T: Deref<Target = U>` |
| `&mut T` → `&mut U` | `T: DerefMut<Target = U>` |
| `&mut T` → `&U` | `T: Deref<Target = U>` (가변을 불변으로 낮추는 것은 항상 안전) |

반대인 **불변 → 가변 변환은 불가능**합니다. 불변 참조가 유일한 참조라는 보장을 할 수 없기 때문입니다.

### 완전한 예제

```rust
use std::ops::{Deref, DerefMut};

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

fn hello(name: &str) -> String {
    format!("안녕, {name}!")
}

fn add_one(n: &mut i32) {
    *n += 1;
}

fn main() {
    let x = 5;
    let y = MyBox::new(x);
    println!("*y = {}", *y);

    let m = MyBox::new(String::from("Rust"));
    println!("{}", hello(&m));

    let mut c = MyBox::new(10);
    add_one(&mut c);
    println!("c = {}", *c);

    let mut v = MyBox::new(vec![1, 2]);
    v.push(3);
    println!("len = {}, v = {:?}", v.len(), *v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deref_gives_inner_value() {
        let y = MyBox::new(5);
        assert_eq!(5, *y);
    }

    #[test]
    fn coercion_from_mybox_string_to_str() {
        let m = MyBox::new(String::from("Rust"));
        assert_eq!(hello(&m), "안녕, Rust!");
        assert_eq!(hello(&(*m)[..]), "안녕, Rust!");
    }

    #[test]
    fn deref_mut_allows_mutation() {
        let mut c = MyBox::new(10);
        add_one(&mut c);
        *c += 5;
        assert_eq!(*c, 16);
    }

    #[test]
    fn method_calls_auto_deref() {
        let mut v = MyBox::new(vec![1, 2]);
        v.push(3);
        assert_eq!(v.len(), 3);
    }
}
```

```text
*y = 5
안녕, Rust!
c = 11
len = 3, v = [1, 2, 3]
```

**예제 따라가기**

- `*y`: `MyBox`는 `Deref`를 구현했으므로 `*(y.deref())`가 되어 `5`가 나옵니다. `Deref`가 없으면 "type `MyBox<i32>` cannot be dereferenced" 오류가 납니다.
- `hello(&m)`: `&MyBox<String>` → `&String` → `&str`로 `deref`가 두 번 자동 적용됩니다.
- `add_one(&mut c)`: `&mut MyBox<i32>`가 `DerefMut`를 통해 `&mut i32`로 바뀝니다. `DerefMut`를 지우면 컴파일되지 않습니다.
- `v.push(3)`, `v.len()`: 메서드 호출에서는 `.` 연산자가 **자동 역참조**를 적용해 `MyBox<Vec<i32>>`에서 `Vec`의 메서드를 찾습니다. `*v`는 `Vec` 자체를 가리키므로 `{:?}`로 출력됩니다.

> **주의:** `Deref`는 "스마트 포인터" 용도입니다. 단순히 상속처럼 메서드를 물려받으려고 일반 구조체에 구현하는 것은 권장되지 않습니다.

## Rc<T>와 공유 소유권

`Rc<T>`(Reference Counted)는 같은 데이터를 여러 곳이 소유하게 해 줍니다. `Rc::clone(&a)`는 데이터를 복제하지 않고 **참조 카운트만 증가**시키며, 카운트가 0이 되면 해제됩니다. `Rc::strong_count`로 확인할 수 있습니다. `Rc`는 스레드 안전하지 않으므로 스레드 간에는 `Arc`를 씁니다(25장).

`Rc<T>`로 얻는 것은 **불변 참조뿐**입니다. 공유하면서 변경하려면 `RefCell`과 조합합니다.

### 왜 `Rc`가 필요한가: `Box`로는 공유할 수 없다

리스트 `a`를 `b`와 `c`가 **꼬리로 함께** 쓰고 싶다고 합시다. `Box`로 만들면 `b`를 만들 때 `a`가 이동(move)되어, `c`를 만들 때 "use of moved value" 오류가 납니다. `Rc`로 바꾸면 소유자를 늘려도 데이터는 한 벌만 존재합니다.

```text
b ─► [3] ─┐
          ├─► [5] ─► [10] ─► Nil    (a가 가리키는 같은 노드, strong_count = 3)
c ─► [4] ─┘
```

### Rc 주요 함수

| 함수 | 동작 |
| --- | --- |
| `Rc::clone(&a)` | 카운트만 +1 (깊은 복사 아님) |
| `Rc::strong_count(&a)` | 현재 소유자 수 |
| `Rc::ptr_eq(&a, &b)` | **같은 할당**을 가리키는지 비교 (`==`는 값 비교) |
| `Rc::get_mut(&mut a)` | 소유자가 나 하나일 때만 `Some(&mut T)` |
| `Rc::make_mut(&mut a)` | 공유 중이면 **복제(clone-on-write)** 후 가변 참조, 단독이면 그대로 (`T: Clone` 필요) |
| `Rc::try_unwrap(a)` | 마지막 소유자일 때만 `Ok(T)`로 값을 꺼냄, 아니면 `Err(a)` |

### 예제: 꼬리 공유와 카운트, 변경 방법

```rust
use std::rc::Rc;

#[derive(Debug)]
enum List {
    Cons(i32, Rc<List>),
    Nil,
}
use List::{Cons, Nil};

impl List {
    fn to_vec(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut cur = self;
        while let Cons(v, next) = cur {
            out.push(*v);
            cur = next;
        }
        out
    }
}

#[derive(Debug, Clone)]
struct Config {
    name: String,
    retries: u32,
}

fn main() {
    // 1. 꼬리를 공유하는 리스트
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    println!("a 생성: count = {}", Rc::strong_count(&a));
    let b = Cons(3, Rc::clone(&a));
    println!("b 생성: count = {}", Rc::strong_count(&a));
    {
        let c = Cons(4, Rc::clone(&a));
        println!("c 생성: count = {}", Rc::strong_count(&a));
        println!("b = {:?}, c = {:?}", b.to_vec(), c.to_vec());
    }
    println!("c 해제: count = {}", Rc::strong_count(&a));

    // 2. ptr_eq: 같은 할당인지 확인
    let x = Rc::new(String::from("hi"));
    let y = Rc::clone(&x);
    let z = Rc::new(String::from("hi"));
    println!("x==y 값 {}, 같은 객체 {}", x == y, Rc::ptr_eq(&x, &y));
    println!("x==z 값 {}, 같은 객체 {}", x == z, Rc::ptr_eq(&x, &z));

    // 3. get_mut / make_mut / try_unwrap
    let mut cfg = Rc::new(Config { name: "base".into(), retries: 3 });
    Rc::get_mut(&mut cfg).unwrap().retries = 5;
    println!("단독 소유: get_mut 성공, retries = {}", cfg.retries);

    let shared = Rc::clone(&cfg);
    println!("공유 중 get_mut = {}", Rc::get_mut(&mut cfg).is_none());
    Rc::make_mut(&mut cfg).name = "copy".into();
    println!("cfg = {:?}, shared = {:?}", cfg, shared);
    println!("ptr_eq = {}", Rc::ptr_eq(&cfg, &shared));

    match Rc::try_unwrap(shared) {
        Ok(c) => println!("꺼냄: {}", c.name),
        Err(_) => println!("다른 소유자가 있음"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_tail_counts() {
        let a = Rc::new(Cons(5, Rc::new(Nil)));
        assert_eq!(Rc::strong_count(&a), 1);
        let b = Cons(3, Rc::clone(&a));
        {
            let c = Cons(4, Rc::clone(&a));
            assert_eq!(Rc::strong_count(&a), 3);
            assert_eq!(c.to_vec(), vec![4, 5]);
        }
        assert_eq!(Rc::strong_count(&a), 2);
        assert_eq!(b.to_vec(), vec![3, 5]);
    }

    #[test]
    fn ptr_eq_vs_value_eq() {
        let x = Rc::new(String::from("hi"));
        let y = Rc::clone(&x);
        let z = Rc::new(String::from("hi"));
        assert!(Rc::ptr_eq(&x, &y));
        assert!(x == z);
        assert!(!Rc::ptr_eq(&x, &z));
    }

    #[test]
    fn get_mut_only_when_unique() {
        let mut cfg = Rc::new(Config { name: "a".into(), retries: 1 });
        assert!(Rc::get_mut(&mut cfg).is_some());
        let _other = Rc::clone(&cfg);
        assert!(Rc::get_mut(&mut cfg).is_none());
    }

    #[test]
    fn make_mut_clones_when_shared() {
        let mut cfg = Rc::new(Config { name: "a".into(), retries: 1 });
        let shared = Rc::clone(&cfg);
        Rc::make_mut(&mut cfg).retries = 9;
        assert_eq!(cfg.retries, 9);
        assert_eq!(shared.retries, 1);
        assert!(!Rc::ptr_eq(&cfg, &shared));
    }

    #[test]
    fn try_unwrap_needs_last_owner() {
        let a = Rc::new(7);
        let b = Rc::clone(&a);
        assert!(Rc::try_unwrap(a).is_err());
        assert_eq!(Rc::try_unwrap(b), Ok(7));
    }
}
```

```text
a 생성: count = 1
b 생성: count = 2
c 생성: count = 3
b = [3, 5, 10], c = [4, 5, 10]
c 해제: count = 2
x==y 값 true, 같은 객체 true
x==z 값 true, 같은 객체 false
단독 소유: get_mut 성공, retries = 5
공유 중 get_mut = true
cfg = Config { name: "copy", retries: 5 }, shared = Config { name: "base", retries: 5 }
ptr_eq = false
꺼냄: base
```

**예제 따라가기**

- **카운트 변화:** `a`가 1, `b`를 만들며 2, 안쪽 블록의 `c`로 3이 됩니다. `c`는 블록이 끝날 때 drop되어 다시 2가 됩니다. `b`는 `main`이 끝날 때까지 살아 있습니다.
- **`==`와 `ptr_eq`:** `x == z`는 내용(`"hi"`)이 같아 `true`지만 서로 다른 할당이라 `ptr_eq`는 `false`입니다. 캐시나 그래프에서 "같은 노드인지" 판별할 때는 `ptr_eq`를 씁니다.
- **`get_mut`:** 단독 소유(카운트 1)일 때만 `Some`입니다. `shared`를 만든 뒤에는 `None`이 되어, 공유 데이터를 몰래 바꾸지 못하게 보호합니다.
- **`make_mut` (clone-on-write):** 공유 중에 호출하면 `Config`를 **복제**해 `cfg`만 새 할당을 가리키게 합니다. 그래서 `cfg.name`은 `"copy"`, `shared.name`은 `"base"`로 갈라지고 `ptr_eq`는 `false`입니다.
- **`try_unwrap`:** `shared`가 마지막 소유자가 된 뒤에야 `Ok(Config)`로 값을 꺼낼 수 있습니다. 소유자가 더 있으면 `Err`로 `Rc`를 되돌려 받습니다.

### Rc 사용 시 주의

- `Rc`는 **스레드 안전하지 않습니다.** 다른 스레드로 보내려 하면 `Rc<T>` cannot be sent between threads safely 오류가 나며, 이때는 `Arc`를 씁니다(25장).
- `Rc<T>` 너머로는 불변 참조만 얻습니다. `*rc += 1`은 컴파일되지 않으므로 `Rc<RefCell<T>>`, `get_mut`, `make_mut` 중 알맞은 방법을 고릅니다.
- `Rc` 순환은 누수를 만듭니다(아래 `Weak` 참고).

## RefCell<T>와 내부 가변성

**내부 가변성**은 값이 불변으로 보이는 상태에서도 내부 데이터를 바꿀 수 있는 패턴입니다. `RefCell<T>`는 빌림 규칙(가변 참조 하나 **또는** 불변 참조 여러 개)을 컴파일이 아니라 **런타임에 검사**합니다.

- `borrow()`: 불변 빌림(`Ref<T>`)
- `borrow_mut()`: 가변 빌림(`RefMut<T>`)
- 규칙을 어기면 **패닉**이 발생합니다. 안전하게 시도하려면 `try_borrow_mut()`를 씁니다.

`Rc<RefCell<T>>`는 "여럿이 소유하고 모두가 수정 가능"한 값을 만드는 대표 조합입니다. 단일 스레드 전용이며 `Cell<T>`(복사 가능한 값용)도 비슷한 역할을 합니다.

### 언제 쓰는가: 컴파일러가 막는 것을 안전하게 우회

`&self`(불변 참조)만 받는 메서드 안에서 내부 상태를 바꿔야 할 때가 있습니다. 대표적인 경우는 트레이트가 `&self`로 정의되어 시그니처를 바꿀 수 없는 상황(테스트용 목 객체), 그리고 불변 메서드 안의 캐시(메모이제이션)입니다. `RefCell`은 "빌림 규칙은 지키되, 검사를 런타임으로 미룬다"는 방식으로 이를 허용합니다.

| 구분 | `Cell<T>` | `RefCell<T>` |
| --- | --- | --- |
| 값에 접근하는 방법 | `get()`(복사), `set()`(교체) | `borrow()`, `borrow_mut()` |
| 대상 타입 | `T: Copy` 위주 (숫자, `bool` 등) | 모든 타입 (`Vec`, `String`, ...) |
| 참조를 빌려주는가 | 아니오 (값을 통째로 넣고 뺌) | 예 (`Ref`, `RefMut` 가드) |
| 위반 시 | 위반 자체가 없음 | 런타임 **패닉** |

### 빌림 규칙이 런타임에 적용되는 방식

`RefCell`은 내부에 빌림 카운터를 두고, `borrow()`가 돌려주는 `Ref`와 `borrow_mut()`가 돌려주는 `RefMut`가 **스코프를 벗어나 drop될 때** 카운터를 되돌립니다.

```text
borrow()      → 불변 카운트 +1   (여러 개 가능)
borrow_mut()  → 가변 표시        (불변·가변 모두 0일 때만 가능)
Ref / RefMut가 drop되면 카운트 복원
```

따라서 `Ref`를 변수에 담아 오래 들고 있으면 그동안 `borrow_mut()`가 패닉합니다. 임시 값으로 한 문장 안에서만 쓰면 문제가 없습니다. 패닉이 걱정되면 `try_borrow()`, `try_borrow_mut()`가 `Result`를 돌려줍니다.

### 예제: 목 객체, Cell과 RefCell, 메모이제이션, 빌림 위반

```rust
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

// 1. &self 메서드 안에서 내부 상태를 바꾸는 목(mock) 객체
trait Messenger {
    fn send(&self, msg: &str);
}

struct MockMessenger {
    sent: RefCell<Vec<String>>,
}

impl Messenger for MockMessenger {
    fn send(&self, msg: &str) {
        self.sent.borrow_mut().push(msg.to_string());
    }
}

struct LimitTracker<'a, M: Messenger> {
    messenger: &'a M,
    max: usize,
}

impl<'a, M: Messenger> LimitTracker<'a, M> {
    fn set_value(&self, value: usize) {
        let ratio = value as f64 / self.max as f64;
        if ratio >= 1.0 {
            self.messenger.send("한도를 초과했습니다");
        } else if ratio >= 0.75 {
            self.messenger.send("경고: 한도의 75%를 넘었습니다");
        }
    }
}

// 2. Cell vs RefCell: 복사 가능한 값은 Cell, 그 외에는 RefCell
struct Counter {
    hits: Cell<u32>,
    names: RefCell<Vec<String>>,
}

impl Counter {
    fn visit(&self, name: &str) {
        self.hits.set(self.hits.get() + 1);
        self.names.borrow_mut().push(name.to_string());
    }
}

// 3. 메모이제이션: 불변 메서드(&self)에서 캐시를 채운다
struct Fib {
    cache: RefCell<HashMap<u64, u64>>,
    calls: Cell<u32>,
}

impl Fib {
    fn get(&self, n: u64) -> u64 {
        if n < 2 {
            return n;
        }
        if let Some(&v) = self.cache.borrow().get(&n) {
            return v;
        }
        self.calls.set(self.calls.get() + 1);
        let v = self.get(n - 1) + self.get(n - 2);
        self.cache.borrow_mut().insert(n, v);
        v
    }
}

fn main() {
    let mock = MockMessenger { sent: RefCell::new(vec![]) };
    let tracker = LimitTracker { messenger: &mock, max: 100 };
    tracker.set_value(50);
    tracker.set_value(80);
    tracker.set_value(120);
    println!("보낸 메시지 {}개: {:?}", mock.sent.borrow().len(), mock.sent.borrow());

    let c = Counter { hits: Cell::new(0), names: RefCell::new(vec![]) };
    c.visit("a");
    c.visit("b");
    println!("hits = {}, names = {:?}", c.hits.get(), c.names.borrow());

    let f = Fib { cache: RefCell::new(HashMap::new()), calls: Cell::new(0) };
    println!("fib(40) = {}, 계산 횟수 = {}", f.get(40), f.calls.get());
    println!("fib(40) 다시 = {}, 계산 횟수 = {}", f.get(40), f.calls.get());

    // 4. 규칙 위반은 런타임 패닉
    let cell = RefCell::new(1);
    let r1 = cell.borrow();
    let r2 = cell.borrow();
    println!("불변 빌림 2개 동시: {} {}", *r1, *r2);
    println!("가변 시도 = {}", cell.try_borrow_mut().is_err());
    drop(r1);
    drop(r2);
    println!("해제 후 가변 시도 = {}", cell.try_borrow_mut().is_ok());

    let result = catch_unwind(AssertUnwindSafe(|| {
        let _m = cell.borrow_mut();
        let _n = cell.borrow_mut();
    }));
    println!("borrow_mut 두 번 -> 패닉 = {}", result.is_err());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_records_messages() {
        let mock = MockMessenger { sent: RefCell::new(vec![]) };
        let t = LimitTracker { messenger: &mock, max: 100 };
        t.set_value(50);
        assert_eq!(mock.sent.borrow().len(), 0);
        t.set_value(80);
        t.set_value(100);
        assert_eq!(mock.sent.borrow().len(), 2);
    }

    #[test]
    fn cell_and_refcell_through_shared_ref() {
        let c = Counter { hits: Cell::new(0), names: RefCell::new(vec![]) };
        c.visit("a");
        c.visit("b");
        assert_eq!(c.hits.get(), 2);
        assert_eq!(*c.names.borrow(), vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn memoized_fib_computes_each_n_once() {
        let f = Fib { cache: RefCell::new(HashMap::new()), calls: Cell::new(0) };
        assert_eq!(f.get(40), 102334155);
        assert_eq!(f.calls.get(), 39);
        assert_eq!(f.get(40), 102334155);
        assert_eq!(f.calls.get(), 39);
    }

    #[test]
    fn many_shared_borrows_ok_but_mut_conflicts() {
        let c = RefCell::new(1);
        {
            let _a = c.borrow();
            let _b = c.borrow();
            assert!(c.try_borrow_mut().is_err());
        }
        assert!(c.try_borrow_mut().is_ok());
    }

    #[test]
    #[should_panic]
    fn double_borrow_mut_panics() {
        let c = RefCell::new(1);
        let _a = c.borrow_mut();
        let _b = c.borrow_mut();
    }
}
```

```text
보낸 메시지 2개: ["경고: 한도의 75%를 넘었습니다", "한도를 초과했습니다"]
hits = 2, names = ["a", "b"]
fib(40) = 102334155, 계산 횟수 = 39
fib(40) 다시 = 102334155, 계산 횟수 = 39
불변 빌림 2개 동시: 1 1
가변 시도 = true
해제 후 가변 시도 = true
borrow_mut 두 번 -> 패닉 = true
```

마지막 줄 직전에 터미널(stderr)에는 `thread 'main' panicked ... RefCell already borrowed` 메시지도 함께 출력됩니다. `catch_unwind`로 패닉을 잡았기 때문에 프로그램은 계속 실행됩니다(설명용이며 실무에서는 패닉을 흐름 제어에 쓰지 않습니다).

**예제 따라가기**

- **목 객체:** `Messenger::send`는 `&self`로 정의되어 있어 `&mut self`로 바꿀 수 없습니다. `sent`를 `RefCell<Vec<String>>`로 두면 `&self`에서도 `borrow_mut().push(...)`로 기록할 수 있고, 테스트에서 `borrow()`로 호출 내용을 검증합니다. 50은 메시지가 없고 80은 경고, 120은 초과로 총 2개입니다.
- **`Cell`과 `RefCell`:** `hits`는 `u32`라 `get()`/`set()`으로 충분하고, `names`처럼 크기가 변하는 `Vec`는 참조를 빌려야 하므로 `RefCell`을 씁니다.
- **메모이제이션:** `get`이 `&self`인데도 `cache`에 값을 채웁니다. `fib(40)`을 처음 구할 때 `n = 2..=40`, 즉 39번만 계산하고, 두 번째 호출은 캐시에서 바로 반환해 횟수가 늘지 않습니다. 재귀 호출(`self.get(n - 1)`) 전에 `borrow()`를 이미 해제했기 때문에 중간의 `borrow_mut()`와 충돌하지 않습니다. 만약 `Ref`를 변수에 담아 재귀 호출까지 들고 있다면 패닉합니다.
- **빌림 위반:** `borrow()` 두 개는 동시에 가능하지만 그동안 `try_borrow_mut()`는 `Err`입니다. `r1`, `r2`를 `drop`하면 다시 `Ok`가 됩니다. `borrow_mut()`를 연속 두 번 호출하면 패닉하며 컴파일 시점에는 잡히지 않습니다.

### RefCell 사용 시 주의

- 컴파일 오류가 사라지는 대신 **버그가 런타임 패닉으로 옮겨집니다.** 빌림 범위(`Ref`, `RefMut`의 수명)를 짧게 유지하세요.
- `RefCell`은 단일 스레드 전용입니다. 스레드 간에는 `Mutex`, `RwLock`을 씁니다(25장).
- 일반적인 소유권 구조로 해결되는 곳에는 쓰지 않습니다. 우선 `&mut`로 설계하고, 불가피할 때만 내부 가변성을 고려합니다.

## Rc<RefCell<T>>: 공유하면서 수정하기

`Rc<T>`는 **여럿이 소유**하게 해 주지만 안쪽은 읽기 전용이고, `RefCell<T>`는 **불변 겉모습 뒤에서 수정**하게 해 주지만 소유자는 하나입니다. 둘을 겹친 `Rc<RefCell<T>>`가 "여럿이 소유하고 모두가 수정 가능"한 값입니다.

| 계층 | 맡은 역할 | 호출 |
|---|---|---|
| `Rc` (바깥) | 소유자를 여러 명으로 늘림, 마지막 소유자가 사라질 때 해제 | `Rc::clone(&x)`, `Rc::strong_count(&x)` |
| `RefCell` (안쪽) | 공유 참조 너머로 값을 읽고 씀, 빌림 규칙을 런타임에 검사 | `x.borrow()`, `x.borrow_mut()` |

`Rc::clone`은 값을 복사하지 않고 카운트만 올리므로 값은 한 곳에만 있습니다. 어느 소유자가 `borrow_mut()`로 고쳐도 **모든 소유자에게 같은 변경이 보입니다.**

### 예제: 공유 계좌, 이체, 로그 클로저

- 창구 두 개(`Teller`)가 같은 계좌를 공유해 입출금합니다.
- `transfer`는 서로 다른 두 계좌를 동시에 수정하며, 같은 계좌일 때의 패닉을 `Rc::ptr_eq`로 막습니다.
- `make_logger`가 돌려주는 클로저 두 개가 같은 로그 벡터를 공유합니다.
- 반복해서 쓰는 타입은 `type Shared<T> = Rc<RefCell<T>>;`로 줄이면 읽기 편합니다.

```rust
use std::cell::RefCell;
use std::rc::Rc;

type Shared<T> = Rc<RefCell<T>>;

fn shared<T>(value: T) -> Shared<T> {
    Rc::new(RefCell::new(value))
}

#[derive(Debug)]
struct Account {
    owner: String,
    balance: i64,
    history: Vec<String>,
}

// 같은 계좌를 여러 창구가 공유한다.
struct Teller {
    name: &'static str,
    account: Shared<Account>,
}

impl Teller {
    fn deposit(&self, amount: i64) {
        let mut acc = self.account.borrow_mut();
        acc.balance += amount;
        acc.history.push(format!("{} +{amount}", self.name));
    }

    fn withdraw(&self, amount: i64) -> Result<(), String> {
        let mut acc = self.account.borrow_mut();
        if acc.balance < amount {
            return Err(format!("{}: 잔액 부족 ({} < {amount})", self.name, acc.balance));
        }
        acc.balance -= amount;
        acc.history.push(format!("{} -{amount}", self.name));
        Ok(())
    }
}

// 서로 다른 두 계좌 사이의 이체. 같은 계좌면 borrow_mut가 두 번 겹쳐 패닉하므로 먼저 걸러낸다.
fn transfer(from: &Shared<Account>, to: &Shared<Account>, amount: i64) -> Result<(), String> {
    if Rc::ptr_eq(from, to) {
        return Err("같은 계좌로는 이체할 수 없습니다".to_string());
    }
    let mut src = from.borrow_mut();
    let mut dst = to.borrow_mut();
    if src.balance < amount {
        return Err(format!("{}: 잔액 부족", src.owner));
    }
    src.balance -= amount;
    dst.balance += amount;
    src.history.push(format!("이체 -{amount} -> {}", dst.owner));
    dst.history.push(format!("이체 +{amount} <- {}", src.owner));
    Ok(())
}

// 클로저가 Rc 복제본을 캡처해 같은 로그에 쓴다.
fn make_logger(log: &Shared<Vec<String>>, prefix: &'static str) -> impl Fn(&str) {
    let log = Rc::clone(log);
    move |msg| log.borrow_mut().push(format!("[{prefix}] {msg}"))
}

fn main() {
    let alice = shared(Account { owner: "alice".into(), balance: 100, history: vec![] });
    let bob = shared(Account { owner: "bob".into(), balance: 50, history: vec![] });

    let t1 = Teller { name: "창구1", account: Rc::clone(&alice) };
    let t2 = Teller { name: "창구2", account: Rc::clone(&alice) };
    t1.deposit(30);
    println!("{:?}", t2.withdraw(500));
    t2.withdraw(80).unwrap();
    println!("alice 잔액 = {}, Rc 개수 = {}", alice.borrow().balance, Rc::strong_count(&alice));

    transfer(&alice, &bob, 20).unwrap();
    println!("같은 계좌: {:?}", transfer(&alice, &alice, 1));
    println!("alice = {:?}", alice.borrow());
    println!("bob   = {:?}", bob.borrow());

    let log = shared(Vec::new());
    let info = make_logger(&log, "info");
    let warn = make_logger(&log, "warn");
    info("시작");
    warn("디스크 부족");
    println!("{:?}, Rc 개수 = {}", log.borrow(), Rc::strong_count(&log));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(owner: &str, balance: i64) -> Shared<Account> {
        shared(Account { owner: owner.into(), balance, history: vec![] })
    }

    #[test]
    fn tellers_share_one_account() {
        let acc = account("a", 100);
        let t1 = Teller { name: "t1", account: Rc::clone(&acc) };
        let t2 = Teller { name: "t2", account: Rc::clone(&acc) };
        t1.deposit(30);
        assert!(t2.withdraw(500).is_err());
        t2.withdraw(80).unwrap();
        assert_eq!(acc.borrow().balance, 50);
        assert_eq!(acc.borrow().history, ["t1 +30", "t2 -80"]);
        assert_eq!(Rc::strong_count(&acc), 3);
    }

    #[test]
    fn transfer_moves_money_and_rejects_same_account() {
        let a = account("a", 100);
        let b = account("b", 0);
        transfer(&a, &b, 40).unwrap();
        assert_eq!((a.borrow().balance, b.borrow().balance), (60, 40));
        assert!(transfer(&a, &b, 1000).is_err());
        assert!(transfer(&a, &a, 1).is_err());
    }

    #[test]
    fn overlapping_borrow_is_detected() {
        let acc = account("a", 1);
        let guard = acc.borrow();
        assert!(acc.try_borrow_mut().is_err());
        drop(guard);
        assert!(acc.try_borrow_mut().is_ok());
    }

    #[test]
    fn closures_share_log() {
        let log = shared(Vec::new());
        let info = make_logger(&log, "info");
        let warn = make_logger(&log, "warn");
        info("a");
        warn("b");
        assert_eq!(*log.borrow(), ["[info] a", "[warn] b"]);
        assert_eq!(Rc::strong_count(&log), 3);
    }
}
```

### 실행 결과

```text
Err("창구2: 잔액 부족 (130 < 500)")
alice 잔액 = 50, Rc 개수 = 3
같은 계좌: Err("같은 계좌로는 이체할 수 없습니다")
alice = Account { owner: "alice", balance: 30, history: ["창구1 +30", "창구2 -80", "이체 -20 -> bob"] }
bob   = Account { owner: "bob", balance: 70, history: ["이체 +20 <- alice"] }
["[info] 시작", "[warn] 디스크 부족"], Rc 개수 = 3
```

### 예제 따라가기

1. **공유 수정:** `alice`와 두 창구가 같은 `Account`를 가리켜 `Rc` 개수가 3입니다. 창구1이 입금한 130원이 창구2에게도 바로 보이고, 출금 실패 메시지에 `130`이 나옵니다.
2. **빌림은 짧게:** 메서드마다 `borrow_mut()`로 얻은 `acc`가 함수 끝에서 사라지므로 다음 호출과 겹치지 않습니다. `main`에서 `alice.borrow().balance`를 출력하는 임시 `Ref`도 그 줄이 끝나면 해제됩니다.
3. **같은 값을 두 번 빌리지 않기:** `transfer(&alice, &alice, 1)`은 `from`과 `to`가 같은 값이라 `borrow_mut()`가 두 번 겹칩니다. `Rc::ptr_eq`로 같은 값인지 먼저 확인해 패닉 대신 `Err`를 돌려줍니다.
4. **클로저와 공유:** `make_logger`는 `Rc::clone`을 클로저 안으로 옮깁니다(`move`). 로그 하나를 `main`과 클로저 둘이 소유해 개수가 3이고, 클로저가 쓴 줄이 `log`에 쌓입니다.

### 패턴과 주의점

- **`Rc<RefCell<T>>`가 어울리는 곳:** 그래프·트리의 공유 노드, GUI 이벤트 핸들러가 함께 쓰는 상태, 테스트용 가짜(mock) 객체가 호출 기록을 남길 때처럼 **소유자를 정적으로 정할 수 없는** 경우입니다.
- **빌림 가드를 오래 들고 있지 않기:** `let g = x.borrow_mut();`를 쥔 채 같은 값을 다시 빌리는 함수를 부르면 패닉합니다. 값을 먼저 꺼내 쓰고 가드를 `drop`하거나, 블록 `{ }`으로 범위를 좁히세요. 불확실하면 `try_borrow_mut()`로 `Result`를 받습니다.
- **복제는 `Rc::clone(&x)`로:** `x.clone()`도 같은 동작이지만 `Rc`의 얕은 복제임이 드러나도록 `Rc::clone`을 관례로 씁니다. 안쪽 값 자체를 복사하려면 `x.borrow().clone()`입니다.
- **순환 주의:** `Rc<RefCell<Node>>`끼리 서로 가리키면 누수가 생깁니다. 부모 링크 같은 되돌아가는 쪽은 `Weak`로 두세요(아래 절).
- **스레드 간 공유 불가:** 둘 다 `!Send`입니다. 스레드에서는 `Arc<Mutex<T>>`를 씁니다(25장).

## Drop과 자원 해제

`Drop` 트레이트는 값이 스코프를 벗어날 때 실행할 정리 코드를 지정합니다. 파일 닫기, 락 해제 등에 쓰이며 RAII 패턴의 근간입니다.

- 변수는 **선언의 역순**으로 drop됩니다.
- `x.drop()`을 직접 호출할 수 없고, 일찍 해제하려면 `std::mem::drop(x)`를 씁니다.
- 구조체의 필드는 선언 순서대로 drop됩니다.

## 순환 참조와 Weak<T>

`Rc` 두 개가 서로를 가리키면 카운트가 0이 되지 않아 **메모리 누수**가 생깁니다(Rust는 누수를 안전성 위반으로 보지 않습니다). 이를 막으려면 소유 관계가 아닌 쪽을 `Weak<T>`로 둡니다.

- `Rc::downgrade(&rc)`로 `Weak`를 만든다. `weak_count`만 증가하고 `strong_count`는 그대로.
- `weak.upgrade()`는 `Option<Rc<T>>`를 반환한다. 대상이 이미 해제되었으면 `None`.
- 트리에서 **부모는 `Weak`, 자식은 `Rc`**로 두는 것이 정석.

### 순환이 누수를 만드는 과정

`a`가 `b`를, `b`가 `a`를 `Rc`로 가리키면 각 값의 strong 카운트는 스코프가 끝나도 1 아래로 내려가지 않습니다.

```text
변수 a, b 해제 전: a.strong = 2 (변수 a + b.other), b.strong = 2 (변수 b + a.other)
변수 a, b 해제 후: a.strong = 1 (b.other),          b.strong = 1 (a.other)  ← 0이 아니므로 drop 안 됨
```

변수가 사라져도 서로가 붙잡고 있어 접근할 방법이 없는데도 메모리는 남습니다.

### Weak 메서드 정리

| 함수 | 동작 |
| --- | --- |
| `Weak::new()` | 아무것도 가리키지 않는 빈 `Weak` (`upgrade()`는 항상 `None`) |
| `Rc::downgrade(&rc)` | `Weak` 생성, `weak_count`만 +1 |
| `weak.upgrade()` | 살아 있으면 `Some(Rc<T>)`(strong +1), 해제되었으면 `None` |
| `weak.strong_count()` | 대상의 현재 strong 카운트 (해제되었으면 0) |
| `Rc::weak_count(&rc)` | 이 값을 가리키는 `Weak` 수 |

`Weak`은 소유권이 없으므로 값을 살려 두지 않습니다. 값은 **strong 카운트가 0이 되는 순간** drop되고, 남아 있는 `Weak`은 `upgrade()`에서 `None`이 됩니다.

### 예제: 누수 재현, Weak로 해결, 옵서버 패턴

```rust
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

thread_local! {
    static DROPPED: Cell<u32> = const { Cell::new(0) };
}

fn dropped() -> u32 {
    DROPPED.with(|d| d.get())
}

fn reset_dropped() {
    DROPPED.with(|d| d.set(0));
}

// 1. 순환 참조: Rc끼리 서로 가리키면 해제되지 않는다
struct Leaky {
    other: RefCell<Option<Rc<Leaky>>>,
}

impl Drop for Leaky {
    fn drop(&mut self) {
        DROPPED.with(|d| d.set(d.get() + 1));
    }
}

fn make_cycle() {
    let a = Rc::new(Leaky { other: RefCell::new(None) });
    let b = Rc::new(Leaky { other: RefCell::new(Some(Rc::clone(&a))) });
    *a.other.borrow_mut() = Some(Rc::clone(&b));
    println!("순환 직후: a={} b={}", Rc::strong_count(&a), Rc::strong_count(&b));
}

// 2. Weak로 끊은 구조: 한쪽을 Weak로 둔다
struct Safe {
    other: RefCell<Weak<Safe>>,
}

impl Drop for Safe {
    fn drop(&mut self) {
        DROPPED.with(|d| d.set(d.get() + 1));
    }
}

fn make_weak_pair() {
    let a = Rc::new(Safe { other: RefCell::new(Weak::new()) });
    let b = Rc::new(Safe { other: RefCell::new(Weak::new()) });
    *a.other.borrow_mut() = Rc::downgrade(&b);
    *b.other.borrow_mut() = Rc::downgrade(&a);
    println!(
        "Weak 쌍: a strong={} weak={}, b strong={} weak={}",
        Rc::strong_count(&a),
        Rc::weak_count(&a),
        Rc::strong_count(&b),
        Rc::weak_count(&b)
    );
}

// 3. 옵서버: 주체는 구독자를 Weak로만 들고 있어 구독자 수명에 간섭하지 않는다
trait Listener {
    fn notify(&self, event: &str);
}

struct Logger {
    name: String,
    log: RefCell<Vec<String>>,
}

impl Listener for Logger {
    fn notify(&self, event: &str) {
        self.log.borrow_mut().push(format!("{}: {event}", self.name));
    }
}

#[derive(Default)]
struct Subject {
    listeners: Vec<Weak<dyn Listener>>,
}

impl Subject {
    fn subscribe(&mut self, l: &Rc<dyn Listener>) {
        self.listeners.push(Rc::downgrade(l));
    }

    // 구독 해제: 같은 Rc를 가리키는 Weak와 이미 죽은 Weak를 함께 제거하고, 제거한 개수를 돌려준다
    fn unsubscribe(&mut self, l: &Rc<dyn Listener>) -> usize {
        let target = Rc::downgrade(l);
        let before = self.listeners.len();
        self.listeners
            .retain(|w| w.strong_count() > 0 && !Weak::ptr_eq(w, &target));
        before - self.listeners.len()
    }

    // 살아 있는 구독자에게만 알리고, 사라진 Weak는 정리한다
    fn emit(&mut self, event: &str) -> usize {
        self.listeners.retain(|w| w.upgrade().is_some());
        for w in &self.listeners {
            if let Some(l) = w.upgrade() {
                l.notify(event);
            }
        }
        self.listeners.len()
    }
}

fn main() {
    reset_dropped();
    make_cycle();
    println!("순환 구조 drop 횟수 = {} (누수)", dropped());

    reset_dropped();
    make_weak_pair();
    println!("Weak 구조 drop 횟수 = {} (정상 해제)", dropped());

    let mut subject = Subject::default();
    let a = Rc::new(Logger { name: "A".into(), log: RefCell::new(vec![]) });
    let b = Rc::new(Logger { name: "B".into(), log: RefCell::new(vec![]) });
    let a_dyn: Rc<dyn Listener> = a.clone();
    let b_dyn: Rc<dyn Listener> = b.clone();
    subject.subscribe(&a_dyn);
    subject.subscribe(&b_dyn);

    println!("1차 구독자 {}명", subject.emit("start"));
    drop(b_dyn);
    drop(b);
    println!("2차 구독자 {}명", subject.emit("tick"));
    println!("A 로그 = {:?}", a.log.borrow());

    println!("A 구독 해제: {}건 제거", subject.unsubscribe(&a_dyn));
    println!("3차 구독자 {}명", subject.emit("tock"));
    println!("A 로그 = {:?}", a.log.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc_cycle_leaks() {
        reset_dropped();
        make_cycle();
        assert_eq!(dropped(), 0);
    }

    #[test]
    fn unsubscribed_listener_stops_receiving() {
        let mut s = Subject::default();
        let a = Rc::new(Logger { name: "A".into(), log: RefCell::new(vec![]) });
        let b = Rc::new(Logger { name: "B".into(), log: RefCell::new(vec![]) });
        let a_dyn: Rc<dyn Listener> = a.clone();
        let b_dyn: Rc<dyn Listener> = b.clone();
        s.subscribe(&a_dyn);
        s.subscribe(&b_dyn);
        assert_eq!(s.unsubscribe(&a_dyn), 1);
        assert_eq!(s.unsubscribe(&a_dyn), 0);
        assert_eq!(s.emit("x"), 1);
        assert!(a.log.borrow().is_empty());
        assert_eq!(b.log.borrow().len(), 1);
    }

    #[test]
    fn weak_pair_is_freed() {
        reset_dropped();
        make_weak_pair();
        assert_eq!(dropped(), 2);
    }

    #[test]
    fn upgrade_returns_none_after_drop() {
        let rc = Rc::new(5);
        let w = Rc::downgrade(&rc);
        assert_eq!(w.upgrade().map(|r| *r), Some(5));
        drop(rc);
        assert!(w.upgrade().is_none());
        assert_eq!(w.strong_count(), 0);
    }

    #[test]
    fn weak_does_not_keep_value_alive() {
        let rc = Rc::new(String::from("x"));
        let w = Rc::downgrade(&rc);
        assert_eq!(Rc::strong_count(&rc), 1);
        assert_eq!(Rc::weak_count(&rc), 1);
        drop(rc);
        assert!(w.upgrade().is_none());
    }

    #[test]
    fn dead_listeners_are_pruned() {
        let mut s = Subject::default();
        let a = Rc::new(Logger { name: "A".into(), log: RefCell::new(vec![]) });
        let b = Rc::new(Logger { name: "B".into(), log: RefCell::new(vec![]) });
        let a_dyn: Rc<dyn Listener> = a.clone();
        let b_dyn: Rc<dyn Listener> = b.clone();
        s.subscribe(&a_dyn);
        s.subscribe(&b_dyn);
        assert_eq!(s.emit("one"), 2);
        drop(b_dyn);
        drop(b);
        assert_eq!(s.emit("two"), 1);
        assert_eq!(a.log.borrow().len(), 2);
    }
}
```

```text
순환 직후: a=2 b=2
순환 구조 drop 횟수 = 0 (누수)
Weak 쌍: a strong=1 weak=1, b strong=1 weak=1
Weak 구조 drop 횟수 = 2 (정상 해제)
1차 구독자 2명
2차 구독자 1명
A 로그 = ["A: start", "A: tick"]
A 구독 해제: 1건 제거
3차 구독자 0명
A 로그 = ["A: start", "A: tick"]
```

**예제 따라가기**

- **누수 재현:** `Leaky`는 `Drop`에서 카운터를 올립니다. `make_cycle()`이 끝나 `a`, `b` 변수가 사라져도 서로의 `other`가 붙잡고 있어 `drop`이 **한 번도 호출되지 않아** 카운터가 `0`입니다. 컴파일도 되고 오류도 없는 조용한 누수입니다.
- **Weak로 해결:** `Safe`는 `other`를 `Weak`로 가집니다. strong 카운트는 변수 하나뿐(`1`)이고 상대가 들고 있는 것은 weak(`1`)입니다. 함수가 끝나면 strong이 0이 되어 둘 다 drop되고 카운터는 `2`가 됩니다. 한쪽만 `Weak`로 바꿔도 순환이 끊기지만, 서로 대등한 관계라면 위처럼 양쪽 모두 `Weak`로 둘 수 있습니다.
- **옵서버 패턴:** `Subject`는 구독자를 `Weak<dyn Listener>`로만 보관하므로, 구독자의 수명은 구독자를 소유한 쪽이 결정합니다. `b`를 `drop`하면 strong이 0이 되어 `upgrade()`가 `None`을 주고, `emit`의 `retain`이 죽은 항목을 정리해 2명에서 1명으로 줄어듭니다. 만약 `Subject`가 `Rc`를 들고 있었다면 구독 해제를 잊을 때마다 구독자가 영영 남았을 것입니다.
- **구독 해제(`unsubscribe`):** `Rc::downgrade(l)`로 만든 `Weak`와 목록의 각 `Weak`를 `Weak::ptr_eq`로 비교해 **같은 할당을 가리키는 항목만** 제거하고, 이미 죽은 항목(`strong_count() == 0`)도 함께 정리해 제거한 개수를 돌려줍니다. 예제에서 `a`를 해제하면 `1건 제거`, 이후 `emit`은 구독자가 `0명`이라 A 로그가 늘지 않습니다. 같은 `Rc`로 다시 호출하면 `0`을 돌려주므로 중복 해제도 안전합니다. 비교는 값(`==`)이 아니라 **포인터 동일성**이라, 이름이 같은 다른 구독자는 건드리지 않습니다.
- **`upgrade()` 후 사용:** `upgrade()`가 돌려주는 `Rc`는 그 순간만 강한 참조이므로, 사용 중에 값이 해제될 걱정 없이 `l.notify(...)`를 호출할 수 있습니다.
- **`const { Cell::new(0) }`:** `thread_local!`의 초기화 식을 `const`로 써서 지연 초기화 비용을 없앤 형태입니다. 카운터를 전역처럼 쓰기 위한 장치일 뿐 `Weak`와는 무관합니다.

### Weak를 쓸 만한 곳

| 상황 | `Rc`(소유) | `Weak`(관찰) |
| --- | --- | --- |
| 트리 | 부모 → 자식 | 자식 → 부모 |
| 옵서버/이벤트 | 구독자를 가진 쪽 | 주체(Subject)의 구독자 목록 |
| 캐시 | 사용자가 들고 있는 값 | 캐시 테이블 (아무도 안 쓰면 자동 만료) |
| 그래프 | 소유 간선 | 뒤로 가는(back) 간선 |

> **참고:** 누수를 찾으려면 `Rc::strong_count`, `Rc::weak_count`를 출력하거나 `Drop`에 로그를 넣어 해제 시점을 확인합니다. 이 장의 예제처럼 카운터를 두면 테스트로도 검증할 수 있습니다.

## 흔한 실수

- `RefCell`에서 `borrow_mut`를 중복 호출해 런타임 패닉이 난다. 빌림 범위를 짧게 유지하세요.
- `Rc::clone`을 `.clone()`으로 쓰면 읽는 사람이 깊은 복사로 오해한다. `Rc::clone(&x)`를 권장합니다.
- `Rc<RefCell<T>>`를 남용한다. 대부분의 경우 단순한 소유권 구조로 충분합니다.
- 서로를 가리키는 `Rc`로 누수를 만든다.
- 일반 구조체에 `Deref`를 구현해 상속처럼 쓴다. `Deref`는 스마트 포인터 용도로만 씁니다.

## 완전한 예제

`Box`로 만든 재귀 리스트, `Rc` 카운트, `Rc<RefCell>` 공유 변경, `Drop` 순서를 한꺼번에 확인합니다.

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}
use List::{Cons, Nil};

impl List {
    fn sum(&self) -> i32 {
        match self {
            Cons(v, rest) => v + rest.sum(),
            Nil => 0,
        }
    }
}

struct Noisy {
    name: &'static str,
    log: Rc<RefCell<Vec<String>>>,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("drop {}", self.name));
    }
}

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("합계 = {}", list.sum());

    let shared = Rc::new(RefCell::new(vec![1, 2]));
    let a = Rc::clone(&shared);
    let b = Rc::clone(&shared);
    a.borrow_mut().push(3);
    b.borrow_mut().push(4);
    println!("{:?}, 카운트 = {}", shared.borrow(), Rc::strong_count(&shared));

    let log = Rc::new(RefCell::new(Vec::new()));
    {
        let _x = Noisy { name: "x", log: Rc::clone(&log) };
        let _y = Noisy { name: "y", log: Rc::clone(&log) };
    }
    println!("{:?}", log.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_list_sum() {
        let l = Cons(1, Box::new(Cons(2, Box::new(Nil))));
        assert_eq!(l.sum(), 3);
        assert_eq!(Nil.sum(), 0);
    }

    #[test]
    fn rc_refcell_shared_mutation() {
        let s = Rc::new(RefCell::new(0));
        let t = Rc::clone(&s);
        *t.borrow_mut() += 5;
        assert_eq!(*s.borrow(), 5);
        assert_eq!(Rc::strong_count(&s), 2);
        drop(t);
        assert_eq!(Rc::strong_count(&s), 1);
    }

    #[test]
    fn drop_runs_in_reverse_order() {
        let log = Rc::new(RefCell::new(Vec::new()));
        {
            let _x = Noisy { name: "x", log: Rc::clone(&log) };
            let _y = Noisy { name: "y", log: Rc::clone(&log) };
        }
        assert_eq!(*log.borrow(), vec!["drop y".to_string(), "drop x".to_string()]);
    }

    #[test]
    fn refcell_double_borrow_is_detected() {
        let c = RefCell::new(1);
        let _m = c.borrow_mut();
        assert!(c.try_borrow_mut().is_err());
    }
}
```

### 실행 결과

```text
합계 = 6
[1, 2, 3, 4], 카운트 = 3
["drop y", "drop x"]
```

### 예제 따라가기

**1. `Box`로 만든 재귀 리스트**

`enum List { Cons(i32, Box<List>), Nil }`에서 `Cons` 안에 `List`를 그대로 넣으면 크기가 무한히 커져 컴파일되지 않습니다. `Box<List>`는 크기가 포인터 하나로 고정되므로 컴파일러가 `List`의 크기를 계산할 수 있습니다. 메모리에는 다음처럼 쌓입니다.

```text
스택: list ─► Cons(1, ●)      (힙)
                      └─► Cons(2, ●)   (힙)
                                └─► Cons(3, ●)   (힙)
                                          └─► Nil
```

`sum()`은 `match self`로 두 경우를 나눕니다. `Cons(v, rest)`이면 `v + rest.sum()`으로 **자기 자신을 재귀 호출**하고, `Nil`이면 `0`을 돌려주며 재귀를 끝냅니다. `rest`는 `&Box<List>`지만 역참조 강제 변환 덕분에 `rest.sum()`처럼 바로 메서드를 호출할 수 있어 `1 + (2 + (3 + 0)) = 6`이 됩니다.

**2. `Rc<RefCell<Vec>>` 공유 변경**

| 코드 | 의미 | `strong_count` |
| --- | --- | --- |
| `let shared = Rc::new(RefCell::new(vec![1, 2]))` | 힙에 `RefCell`로 감싼 벡터를 만들고 소유자 1명 | 1 |
| `let a = Rc::clone(&shared)` | 벡터를 복제하지 않고 카운트만 증가 | 2 |
| `let b = Rc::clone(&shared)` | 한 번 더 증가 | 3 |
| `a.borrow_mut().push(3)` | `a`를 통해 **같은 벡터**에 추가 | 3 |
| `b.borrow_mut().push(4)` | `b`를 통해 같은 벡터에 추가 | 3 |

`a`, `b`, `shared`는 모두 **하나의 벡터**를 가리키므로 어느 쪽으로 바꿔도 `shared.borrow()`에서 `[1, 2, 3, 4]`가 보이고, 소유자가 3명이라 `카운트 = 3`이 출력됩니다. `Rc`만으로는 불변 참조밖에 얻지 못하므로, 변경은 `RefCell`의 `borrow_mut()`가 맡습니다. 여기서 `borrow_mut()`가 돌려주는 `RefMut`는 **그 문장이 끝나면 바로 반납**되기 때문에 `a`와 `b`가 차례로 써도 런타임 패닉이 나지 않습니다.

**3. `Drop` 순서와 로그 공유**

`Noisy`는 `drop`이 호출될 때 `"drop 이름"`을 공유 로그에 남깁니다. 로그를 `Rc<RefCell<Vec<String>>>`로 만든 이유는 `Noisy` 값 두 개와 `main`이 **같은 로그를 함께 소유하고 수정**해야 하기 때문입니다.

안쪽 `{ ... }` 블록이 끝나면 `_y`가 먼저, `_x`가 나중에 해제됩니다. 변수는 **선언의 역순**으로 drop되므로 로그는 `["drop y", "drop x"]`입니다. 변수 이름을 `_`가 아니라 `_x`, `_y`로 지은 점도 중요합니다. `let _ = ...`는 값을 **즉시** 버리지만 `_x`는 블록 끝까지 살아 있습니다.

### 이 예제에서 자주 막히는 지점

- **`Cons(1, Cons(2, Nil))`처럼 `Box` 없이 쓰면?** `recursive type has infinite size` 오류가 납니다.
- **`a.borrow_mut()`를 변수에 담아 두면?** `let m = a.borrow_mut();`를 유지한 채 `b.borrow_mut()`를 호출하면 런타임에 `already borrowed` 패닉이 납니다. 테스트 `refcell_double_borrow_is_detected`가 이 상황을 `try_borrow_mut()`로 안전하게 확인합니다.
- **`Rc::strong_count`가 기대와 다르면?** `Rc::clone`을 할 때마다 늘고, 복제본이 스코프를 벗어나거나 `drop`될 때 줄어듭니다. 테스트 `rc_refcell_shared_mutation`의 `drop(t)` 전후 값(2 → 1)을 보면 확인할 수 있습니다.

## 트리와 Weak 부모 링크

자식은 `Rc`로 소유하고 부모는 `Weak`로 참조해 순환을 막는 전형적인 구조입니다.

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Node {
    fn new(value: i32) -> Rc<Node> {
        Rc::new(Node {
            value,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![]),
        })
    }

    fn add_child(parent: &Rc<Node>, child: Rc<Node>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(child);
    }

    fn parent_value(&self) -> Option<i32> {
        self.parent.borrow().upgrade().map(|p| p.value)
    }
}

fn main() {
    let leaf = Node::new(3);
    println!("부모 = {:?}", leaf.parent_value());
    {
        let branch = Node::new(5);
        Node::add_child(&branch, Rc::clone(&leaf));
        println!("부모 = {:?}", leaf.parent_value());
        println!("branch strong={} weak={}", Rc::strong_count(&branch), Rc::weak_count(&branch));
    }
    println!("부모 = {:?}", leaf.parent_value());
    println!("leaf strong = {}", Rc::strong_count(&leaf));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_link_is_weak() {
        let leaf = Node::new(1);
        let branch = Node::new(2);
        Node::add_child(&branch, Rc::clone(&leaf));
        assert_eq!(leaf.parent_value(), Some(2));
        assert_eq!(Rc::strong_count(&branch), 1);
        assert_eq!(Rc::weak_count(&branch), 1);
        assert_eq!(branch.children.borrow().len(), 1);
    }

    #[test]
    fn parent_dropped_gives_none() {
        let leaf = Node::new(1);
        {
            let branch = Node::new(2);
            Node::add_child(&branch, Rc::clone(&leaf));
        }
        assert_eq!(leaf.parent_value(), None);
        assert_eq!(Rc::strong_count(&leaf), 1);
    }
}
```

### 실행 결과

```text
부모 = None
부모 = Some(5)
branch strong=1 weak=1
부모 = None
leaf strong = 1
```

### 예제 따라가기

**`Node`의 구조**

- `children: RefCell<Vec<Rc<Node>>>`: 자식은 `Rc`로 **소유**합니다. 부모가 살아 있는 동안 자식도 살아 있어야 하기 때문입니다.
- `parent: RefCell<Weak<Node>>`: 부모는 `Weak`로 **관찰만** 합니다. 자식이 부모를 `Rc`로 잡으면 서로를 가리키는 순환이 되어 카운트가 0이 되지 않습니다.
- 두 필드를 `RefCell`로 감싼 이유는 `Rc<Node>` 너머로는 불변 참조만 얻을 수 있어서, 노드를 만든 **뒤에** 부모 링크와 자식 목록을 바꾸기 위해서입니다.

**단계별 카운트 변화**

| 시점 | `leaf` strong | `branch` strong | `branch` weak | `leaf.parent_value()` |
| --- | --- | --- | --- | --- |
| `leaf` 생성 직후 | 1 | - | - | `None` (`Weak::new()`는 가리키는 대상이 없음) |
| `branch` 생성 | 1 | 1 | 0 | `None` |
| `add_child(&branch, Rc::clone(&leaf))` | **2** (`leaf` + `branch.children`) | 1 | **1** (`leaf.parent`) | `Some(5)` |
| 안쪽 블록 끝, `branch` drop | **1** (`children`이 함께 해제됨) | 0 → 해제 | - | `None` |

`add_child`는 두 가지를 합니다. `Rc::downgrade(parent)`로 만든 `Weak`를 자식의 `parent`에 넣고(**weak 카운트만 증가**), 자식 `Rc`를 부모의 `children`에 넣습니다(자식의 strong 카운트 증가). 부모의 strong 카운트는 그대로 `1`이므로 출력의 `branch strong=1 weak=1`이 나옵니다.

**`parent_value()`가 안전한 이유**

`self.parent.borrow().upgrade()`는 `Option<Rc<Node>>`를 반환합니다. 부모가 살아 있으면 `Some(Rc)`로 잠시 강한 참조를 얻어 `.map(|p| p.value)`로 값만 꺼내고, 이미 해제되었으면 `None`입니다. 블록이 끝나 `branch`가 해제된 뒤 마지막 `부모 = None`이 나오는 것이 그 증거이고, 해제된 메모리를 가리키는 **댕글링 참조가 생기지 않습니다**.

**`Weak`을 `Rc`로 바꾸면?**

`parent`를 `Rc<Node>`로 만들면 `branch`와 `leaf`가 서로의 카운트를 붙잡습니다. 블록이 끝나도 `branch`의 strong 카운트가 1로 남아 해제되지 않고, `leaf`도 함께 남는 **메모리 누수**가 됩니다. 출력의 마지막 `leaf strong = 1`은 순환 없이 모두 정리되었다는 뜻입니다.

## PowerShell에서 테스트

```powershell
rustc --edition=2024 smart-pointers.rs
.\smart-pointers.exe

rustc --edition=2024 --test smart-pointers.rs
.\smart-pointers.exe
```

## 참고 자료

- [The Rust Book - 스마트 포인터](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
- [The Rust Book - Deref 트레이트](https://doc.rust-lang.org/book/ch15-02-deref.html)
- [The Rust Book - Rc<T>](https://doc.rust-lang.org/book/ch15-04-rc.html)
- [The Rust Book - 순환 참조](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)
- [std::rc](https://doc.rust-lang.org/std/rc/index.html)
- [std::cell::RefCell](https://doc.rust-lang.org/std/cell/struct.RefCell.html)
- [Rust By Example - Box, stack and heap](https://doc.rust-lang.org/rust-by-example/std/box.html)
