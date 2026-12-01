# 동시성

Rust는 "두려움 없는 동시성(fearless concurrency)"을 내세웁니다. 소유권과 타입 시스템이 데이터 레이스를 **컴파일 시점**에 막아 주기 때문입니다. 이 장에서는 표준 라이브러리만으로 스레드를 만들고, 채널로 메시지를 주고받고, `Arc<Mutex<T>>`로 상태를 공유하며, 이를 뒷받침하는 `Send`와 `Sync` 트레이트를 살펴봅니다.

## 스레드와 move 클로저

`std::thread::spawn`은 클로저를 새 OS 스레드에서 실행하고 `JoinHandle<T>`를 돌려줍니다. `join()`을 호출하면 스레드가 끝날 때까지 기다리고, 클로저의 반환값을 `Result<T, _>`로 받습니다. 스레드가 패닉하면 `join()`이 `Err`를 반환합니다.

스레드는 호출한 함수보다 오래 살 수 있으므로, 클로저가 바깥 변수를 빌리면 안 됩니다. 값의 소유권을 클로저로 넘기려면 `move` 키워드를 씁니다.

| 도구 | 역할 |
| --- | --- |
| `thread::spawn` | 새 스레드 시작, `JoinHandle` 반환 |
| `JoinHandle::join` | 종료 대기, 반환값 또는 패닉 수신 |
| `thread::scope` | 지역 변수를 빌려 쓰는 스코프 스레드 |
| `thread::sleep` | 현재 스레드를 일정 시간 재움 |
| `move` 클로저 | 캡처한 변수의 소유권을 스레드로 이동 |

### 스코프 스레드

`thread::scope`는 스코프가 끝나기 전에 모든 스레드가 종료됨을 보장하므로, `move` 없이 지역 변수를 안전하게 빌릴 수 있습니다.

## 메시지 전달: 채널 mpsc

`std::sync::mpsc`는 multiple producer, single consumer 채널입니다. `channel()`은 `(Sender<T>, Receiver<T>)`를 반환합니다.

- `Sender`는 `clone()`으로 여러 생산자에게 나눠 줄 수 있습니다.
- `send(v)`는 값의 소유권을 채널로 옮깁니다. 수신자가 사라졌으면 `Err`입니다.
- `recv()`는 값이 올 때까지 블로킹하며, 모든 `Sender`가 drop되면 `Err`를 반환합니다.
- `Receiver`는 이터레이터로도 쓸 수 있어 `for v in rx`로 모든 메시지를 소비합니다.
- `try_recv()`와 `recv_timeout()`은 블로킹하지 않거나 시간 제한을 둡니다.

원본 `tx`를 drop하지 않으면 `for v in rx`가 끝나지 않는 흔한 실수를 조심하세요.

## 공유 상태: Arc와 Mutex

여러 스레드가 같은 데이터를 변경해야 한다면 `Arc<Mutex<T>>`를 씁니다.

- `Arc<T>`는 원자적 참조 카운트 스마트 포인터입니다. `Rc<T>`와 달리 스레드 사이에서 안전합니다.
- `Mutex<T>`는 한 번에 한 스레드만 내부 값에 접근하게 합니다. `lock()`은 `MutexGuard`를 돌려주고, guard가 drop되면 잠금이 풀립니다.
- 잠금을 쥔 채 스레드가 패닉하면 뮤텍스는 "poisoned" 상태가 되어 `lock()`이 `Err`를 반환합니다.
- 읽기가 많다면 `RwLock<T>`, 단순 카운터라면 `AtomicUsize` 같은 원자 타입이 더 낫습니다.

## Send와 Sync

두 트레이트는 컴파일러가 자동으로 구현해 주는 마커 트레이트입니다.

| 트레이트 | 의미 | 예 |
| --- | --- | --- |
| `Send` | 값의 소유권을 다른 스레드로 보내도 안전 | `Rc<T>`는 `Send`가 아님 |
| `Sync` | `&T`를 여러 스레드가 공유해도 안전 | `Cell<T>`, `RefCell<T>`는 `Sync`가 아님 |

`T: Sync`이면 `&T: Send`입니다. `thread::spawn`은 클로저가 `Send + 'static`을 요구하기 때문에, `Rc`를 스레드로 보내려 하면 컴파일 오류가 납니다. 이것이 데이터 레이스를 컴파일 시점에 막는 핵심입니다.

## 완전한 예제

여러 워커 스레드가 `Arc<Mutex<Vec<u64>>>`에 결과를 쌓고, 합계를 채널로 돌려주는 프로그램입니다.

```rust
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

fn parallel_sum(data: Vec<u64>, workers: usize) -> u64 {
    let data = Arc::new(data);
    let (tx, rx) = mpsc::channel();
    let chunk = data.len().div_ceil(workers.max(1)).max(1);

    let mut handles = Vec::new();
    for w in 0..workers {
        let data = Arc::clone(&data);
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            let start = (w * chunk).min(data.len());
            let end = ((w + 1) * chunk).min(data.len());
            let s: u64 = data[start..end].iter().sum();
            tx.send(s).unwrap();
        }));
    }
    drop(tx);

    for h in handles {
        h.join().unwrap();
    }
    rx.iter().sum()
}

fn count_with_mutex(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    *counter.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let total = *counter.lock().unwrap();
    total
}

fn main() {
    let data: Vec<u64> = (1..=100).collect();
    println!("sum = {}", parallel_sum(data, 4));
    println!("count = {}", count_with_mutex(4, 1000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_in_parallel() {
        assert_eq!(parallel_sum((1..=100).collect(), 4), 5050);
        assert_eq!(parallel_sum(vec![], 3), 0);
        assert_eq!(parallel_sum(vec![7], 8), 7);
    }

    #[test]
    fn mutex_counter_is_exact() {
        assert_eq!(count_with_mutex(8, 500), 4000);
    }
}
```

## 스코프 스레드와 Send 확인 예제

`thread::scope`로 지역 슬라이스를 빌려 쓰고, 컴파일 타임에 `Send`를 검사하는 헬퍼를 만들어 봅니다.

```rust
use std::thread;

fn assert_send<T: Send>() {}

fn max_of_halves(v: &[i32]) -> Option<i32> {
    if v.is_empty() {
        return None;
    }
    let (a, b) = v.split_at(v.len() / 2);
    thread::scope(|s| {
        let h1 = s.spawn(|| a.iter().copied().max());
        let h2 = s.spawn(|| b.iter().copied().max());
        h1.join().unwrap().into_iter().chain(h2.join().unwrap()).max()
    })
}

fn main() {
    assert_send::<Vec<String>>();
    let v = [3, 9, 2, 7, 5];
    println!("max = {:?}", max_of_halves(&v));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_max() {
        assert_eq!(max_of_halves(&[3, 9, 2, 7, 5]), Some(9));
        assert_eq!(max_of_halves(&[4]), Some(4));
        assert_eq!(max_of_halves(&[]), None);
    }

    #[test]
    fn types_are_send() {
        assert_send::<std::sync::Arc<std::sync::Mutex<i32>>>();
    }
}
```

## PowerShell에서 테스트

```powershell
rustc --edition=2024 concurrency.rs -o concurrency.exe
.\concurrency.exe
rustc --edition=2024 --test concurrency.rs -o concurrency_test.exe
.\concurrency_test.exe
```

## 참고 자료

- [The Rust Book: Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [std::thread](https://doc.rust-lang.org/std/thread/index.html)
- [std::sync::mpsc](https://doc.rust-lang.org/std/sync/mpsc/index.html)
- [std::sync::Mutex](https://doc.rust-lang.org/std/sync/struct.Mutex.html)
- [Rust by Example: Threads](https://doc.rust-lang.org/rust-by-example/std_misc/threads.html)
