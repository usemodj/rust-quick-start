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

## Rc<T>와 공유 소유권

`Rc<T>`(Reference Counted)는 같은 데이터를 여러 곳이 소유하게 해 줍니다. `Rc::clone(&a)`는 데이터를 복제하지 않고 **참조 카운트만 증가**시키며, 카운트가 0이 되면 해제됩니다. `Rc::strong_count`로 확인할 수 있습니다. `Rc`는 스레드 안전하지 않으므로 스레드 간에는 `Arc`를 씁니다(25장).

`Rc<T>`로 얻는 것은 **불변 참조뿐**입니다. 공유하면서 변경하려면 `RefCell`과 조합합니다.

## RefCell<T>와 내부 가변성

**내부 가변성**은 값이 불변으로 보이는 상태에서도 내부 데이터를 바꿀 수 있는 패턴입니다. `RefCell<T>`는 빌림 규칙(가변 참조 하나 **또는** 불변 참조 여러 개)을 컴파일이 아니라 **런타임에 검사**합니다.

- `borrow()`: 불변 빌림(`Ref<T>`)
- `borrow_mut()`: 가변 빌림(`RefMut<T>`)
- 규칙을 어기면 **패닉**이 발생합니다. 안전하게 시도하려면 `try_borrow_mut()`를 씁니다.

`Rc<RefCell<T>>`는 "여럿이 소유하고 모두가 수정 가능"한 값을 만드는 대표 조합입니다. 단일 스레드 전용이며 `Cell<T>`(복사 가능한 값용)도 비슷한 역할을 합니다.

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

## 흔한 실수

- `RefCell`에서 `borrow_mut`를 중복 호출해 런타임 패닉이 난다. 빌림 범위를 짧게 유지하세요.
- `Rc::clone`을 `.clone()`으로 쓰면 읽는 사람이 깊은 복사로 오해한다. `Rc::clone(&x)`를 권장합니다.
- `Rc<RefCell<T>>`를 남용한다. 대부분의 경우 단순한 소유권 구조로 충분합니다.
- 서로를 가리키는 `Rc`로 누수를 만든다.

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

## PowerShell에서 테스트

```powershell
rustc --edition=2024 smart-pointers.rs
.\smart-pointers.exe

rustc --edition=2024 --test smart-pointers.rs
.\smart-pointers.exe
```

## 참고 자료

- [The Rust Book - 스마트 포인터](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
- [The Rust Book - Rc<T>](https://doc.rust-lang.org/book/ch15-04-rc.html)
- [The Rust Book - 순환 참조](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html)
- [std::rc](https://doc.rust-lang.org/std/rc/index.html)
- [std::cell::RefCell](https://doc.rust-lang.org/std/cell/struct.RefCell.html)
- [Rust By Example - Box, stack and heap](https://doc.rust-lang.org/rust-by-example/std/box.html)
