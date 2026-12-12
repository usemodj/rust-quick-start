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

```text
sum = 5050
count = 4000
```

### 예제 따라가기

**1. `parallel_sum`: 읽기 전용 데이터는 `Arc`만으로 공유**

- 데이터를 `Arc<Vec<u64>>`로 감싸 워커마다 `Arc::clone`해 넘깁니다. 읽기만 하므로 `Mutex`가 필요 없고, 복제는 카운트만 올릴 뿐 벡터를 복사하지 않습니다.
- `chunk = len.div_ceil(workers)`로 구간 크기를 정하고, 워커 `w`는 `[w*chunk, (w+1)*chunk)` 구간을 `min(data.len())`으로 잘라 맡습니다. 데이터가 비어 있거나 워커가 더 많아도 범위가 비어 합이 `0`일 뿐 패닉하지 않습니다(테스트가 `vec![]`와 `vec![7]`, 워커 8개로 확인).
- 각 워커는 부분합을 `tx.send(s)`로 보냅니다. 스레드마다 `tx.clone()`을 가져가므로 **원본 `tx`를 `drop(tx)`로 닫아야** 모든 송신자가 사라진 뒤 `rx.iter()`가 끝납니다. 이 줄을 빼면 `sum()`이 영원히 기다립니다.
- `join()` 후 `rx.iter().sum()`으로 합칩니다. 합은 순서에 상관없으므로 워커의 완료 순서가 달라도 결과는 같은 `5050`입니다.

**2. `count_with_mutex`: 쓰기가 필요하면 `Arc<Mutex<T>>`**

- `*counter.lock().unwrap() += 1`에서 `lock()`이 돌려준 `MutexGuard`는 그 문장이 끝나면 drop되어 잠금이 풀립니다. 그래서 4개 스레드가 1000번씩 더해도 `4000`이 정확히 나옵니다. 락이 없다면 읽기-수정-쓰기가 겹쳐 값이 덜 나옵니다.
- 마지막에 `let total = *counter.lock().unwrap();`로 값을 꺼내 변수에 담은 뒤 반환합니다. 락 guard가 함수 끝까지 남아 반환값 계산과 얽히는 것을 피하는 관용구입니다.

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

```text
max = Some(9)
```

### 예제 따라가기

- **`thread::scope`로 지역 슬라이스 빌리기:** `a`, `b`는 `v`의 일부를 빌린 `&[i32]`입니다. 일반 `spawn`이라면 `'static`을 요구해 컴파일되지 않지만, 스코프 스레드는 `scope` 블록이 끝나기 전에 모두 종료됨이 보장되어 `move` 없이 빌릴 수 있습니다.
- **반으로 나눠 최댓값 구하기:** `split_at`으로 반씩 나눠 두 스레드가 각각 `max()`를 구합니다. 각 `join()`은 `Option<i32>`를 돌려주므로 `into_iter().chain(...)`으로 이어 붙여 최종 `max()`를 구합니다. 빈 슬라이스는 앞에서 `None`을 돌려주고, 원소가 하나여도 한쪽이 비어 `None`일 뿐 결과는 정상입니다.
- **`assert_send::<T>()`:** 본문은 비어 있지만 `T: Send`가 아니면 컴파일이 실패합니다. `Vec<String>`과 `Arc<Mutex<i32>>`는 통과합니다. `assert_send::<Rc<i32>>()`로 바꾸면 컴파일 오류가 나서, 타입 시스템이 스레드 안전성을 검사하는 모습을 직접 볼 수 있습니다.

## 채널과 공유 상태, 무엇을 쓸까

| 상황 | 알맞은 도구 | 이유 |
| --- | --- | --- |
| 단계별로 데이터를 흘려 보냄(파이프라인, 작업 큐) | `mpsc` 채널 | 소유권이 넘어가 공유 자체가 없음 |
| 읽기 전용 데이터를 여럿이 사용 | `Arc<T>` | 변경이 없으므로 락이 필요 없음 |
| 여러 스레드가 같은 값을 수정 | `Arc<Mutex<T>>` | 한 번에 하나만 접근 |
| 읽기가 많고 쓰기가 드묾 | `Arc<RwLock<T>>` | 읽기는 동시에 허용 |
| 카운터, 플래그 | `AtomicUsize`, `AtomicBool` | 락 없이 한 연산으로 처리 |
| 조건이 될 때까지 기다림 | `Condvar` + `Mutex` | 바쁘게 돌지 않고 잠듦 |
| 지역 변수를 빌려 쓰는 단기 병렬 처리 | `thread::scope` | `move`와 `Arc` 불필요 |

Go의 격언처럼 "메모리를 공유해 통신하지 말고, 통신으로 메모리를 공유하라"를 따르면 채널이 먼저 후보입니다. 다만 캐시나 카운터처럼 상태 자체를 함께 쓰는 문제는 공유 상태가 더 자연스럽습니다.

## 채널 패턴 예제

- **파이프라인:** 생산 → 제곱 → 합산 세 단계를 채널로 연결합니다. 앞 단계가 끝나 `tx`가 drop되면 다음 단계의 `for v in rx`가 자연스럽게 끝납니다.
- **용량 제한 채널 `sync_channel(n)`:** 버퍼가 가득 차면 `send`가 블로킹되고 `try_send`는 `Full`을 돌려줍니다. 생산이 소비보다 빠를 때 메모리가 무한히 늘지 않도록 **역압(backpressure)**을 줍니다.
- **수신 상태 구분:** `try_recv`의 `Empty`(아직 없음)와 `Disconnected`(송신자 모두 소멸), `recv_timeout`의 `Timeout`은 서로 다른 상황입니다.
- **결과 순서 복원:** 스레드 완료 순서는 비결정적이므로 `(id, 값)`을 보내고 받은 뒤 정렬합니다.

```rust
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError, TrySendError};
use std::thread;
use std::time::Duration;

// 3단계 파이프라인: 생산 -> 제곱 -> 합산. 각 단계는 채널로만 연결된다.
fn pipeline(n: u32) -> u32 {
    let (tx1, rx1) = mpsc::channel();
    let (tx2, rx2) = mpsc::channel();
    let producer = thread::spawn(move || {
        for i in 1..=n {
            tx1.send(i).unwrap();
        }
    });
    let squarer = thread::spawn(move || {
        for v in rx1 {
            tx2.send(v * v).unwrap();
        }
    });
    let total = rx2.iter().sum();
    producer.join().unwrap();
    squarer.join().unwrap();
    total
}

// 용량이 정해진 채널: 가득 차면 send는 블로킹되고 try_send는 Full을 돌려준다.
fn bounded_demo() -> (bool, Vec<u32>) {
    let (tx, rx) = mpsc::sync_channel::<u32>(1);
    tx.try_send(1).unwrap();
    let full = matches!(tx.try_send(2), Err(TrySendError::Full(2)));
    let producer = thread::spawn(move || {
        for i in 3..6 {
            tx.send(i).unwrap(); // 수신자가 꺼낼 때까지 기다린다
        }
    });
    let got: Vec<u32> = rx.iter().collect();
    producer.join().unwrap();
    (full, got)
}

// 비어 있음, 시간 초과, 송신자 소멸을 구분한다.
fn receive_states() -> (bool, bool, bool) {
    let (tx, rx) = mpsc::channel::<i32>();
    let empty = rx.try_recv() == Err(TryRecvError::Empty);
    let timeout = rx.recv_timeout(Duration::from_millis(20)) == Err(RecvTimeoutError::Timeout);
    drop(tx);
    let disconnected = rx.try_recv() == Err(TryRecvError::Disconnected);
    (empty, timeout, disconnected)
}

// 스레드가 끝나는 순서는 매번 다르므로 (id, 값)을 보내 받은 뒤 정렬한다.
fn ordered_results(n: usize) -> Vec<usize> {
    let (tx, rx) = mpsc::channel();
    for id in 0..n {
        let tx = tx.clone();
        thread::spawn(move || tx.send((id, id * 10)).unwrap());
    }
    drop(tx);
    let mut results: Vec<(usize, usize)> = rx.iter().collect();
    results.sort();
    results.into_iter().map(|(_, value)| value).collect()
}

fn main() {
    println!("파이프라인 합 = {}", pipeline(10));
    println!("bounded = {:?}", bounded_demo());
    println!("수신 상태 = {:?}", receive_states());
    println!("정렬된 결과 = {:?}", ordered_results(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_sums_squares() {
        assert_eq!(pipeline(10), 385);
        assert_eq!(pipeline(0), 0);
    }

    #[test]
    fn bounded_channel_reports_full_and_keeps_order() {
        assert_eq!(bounded_demo(), (true, vec![1, 3, 4, 5]));
    }

    #[test]
    fn receive_states_are_distinguished() {
        assert_eq!(receive_states(), (true, true, true));
    }

    #[test]
    fn results_are_sorted_by_id() {
        assert_eq!(ordered_results(5), [0, 10, 20, 30, 40]);
    }
}
```

```text
파이프라인 합 = 385
bounded = (true, [1, 3, 4, 5])
수신 상태 = (true, true, true)
정렬된 결과 = [0, 10, 20, 30, 40]
```

### 예제 따라가기

1. **파이프라인:** `1..=10`의 제곱합 `385`입니다. `producer`가 끝나면 `tx1`이 drop되어 `squarer`의 `for v in rx1`이 끝나고, 그러면 `tx2`도 drop되어 메인의 `rx2.iter().sum()`이 끝납니다. **송신자가 사라지는 연쇄**가 종료 신호입니다.
2. **용량 1의 `sync_channel`:** 첫 `try_send(1)`은 버퍼에 들어가고, 두 번째는 가득 차 `Full(2)`로 값 `2`를 되돌려 줍니다(값이 사라지지 않음). 이어 생산자가 `3, 4, 5`를 `send`하는 동안 메인이 소비하므로 결과는 `[1, 3, 4, 5]`이고 `2`는 보내지 않았기 때문에 빠집니다.
3. **수신 상태:** 아직 아무것도 안 보냈을 때 `try_recv`는 `Empty`, `recv_timeout(20ms)`는 `Timeout`입니다. `tx`를 drop한 뒤에는 `Disconnected`로 바뀝니다. "지금은 없음"과 "앞으로도 없음"을 구분할 수 있습니다.
4. **순서 복원:** 5개 스레드의 도착 순서는 실행마다 다르지만 `(id, 값)`을 정렬하면 항상 `[0, 10, 20, 30, 40]`입니다.

## 공유 상태 도구 예제

- **`AtomicUsize`:** 카운터는 `Mutex`보다 `fetch_add`가 가볍습니다. `Ordering::Relaxed`는 "이 값만 정확하면 된다"는 뜻이고, 다른 데이터와의 순서를 보장해야 하면 `Acquire/Release`나 `SeqCst`를 씁니다. 처음에는 `SeqCst`가 안전한 기본입니다.
- **`RwLock`:** `read()`는 여러 스레드가 동시에, `write()`는 단독으로 잡습니다. 읽기 위주인 캐시에 알맞습니다.
- **poisoning과 복구:** 락을 쥔 채 패닉한 스레드가 있으면 `Mutex`는 poisoned가 됩니다. `lock()`의 `Err`에서 `into_inner()`로 guard를 꺼내 값을 되찾을 수 있습니다. 값이 일관된지 판단은 직접 해야 합니다.
- **`try_lock`:** 이미 잠겨 있으면 기다리지 않고 `Err`를 돌려줘 교착을 피하거나 다른 일을 먼저 하게 합니다.
- **`Condvar`:** 조건이 참이 될 때까지 락을 풀고 잠들었다가 `notify_one`으로 깨어납니다. 가짜 깨어남(spurious wakeup)이 있으므로 **반드시 `while !조건` 루프 안에서** 기다립니다.

```rust
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread;

// 단순 카운터는 락 없이 원자 연산으로 충분하다.
fn atomic_count(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    counter.load(Ordering::SeqCst)
}

// 읽기는 여럿이 동시에, 쓰기는 혼자서.
fn rwlock_cache() -> (usize, Option<i32>) {
    let cache = Arc::new(RwLock::new(HashMap::new()));
    cache.write().unwrap().insert("a", 1);
    let readers: Vec<_> = (0..4)
        .map(|_| {
            let cache = Arc::clone(&cache);
            thread::spawn(move || cache.read().unwrap().get("a").copied())
        })
        .collect();
    let hits = readers
        .into_iter()
        .filter_map(|h| h.join().unwrap())
        .count();
    cache.write().unwrap().insert("b", 2);
    let b = cache.read().unwrap().get("b").copied();
    (hits, b)
}

// 락을 쥔 채 패닉하면 poisoned가 되지만, into_inner로 값을 되찾을 수 있다.
fn poison_recovery() -> (bool, i32) {
    let m = Arc::new(Mutex::new(1));
    let m2 = Arc::clone(&m);
    let _ = thread::spawn(move || {
        let mut guard = m2.lock().unwrap();
        *guard = 42;
        panic!("의도한 패닉");
    })
    .join();
    let poisoned = m.is_poisoned();
    let value = *m.lock().unwrap_or_else(|e| e.into_inner());
    (poisoned, value)
}

// 락이 이미 잡혀 있으면 try_lock은 기다리지 않고 Err를 돌려준다.
fn try_lock_demo() -> (bool, bool) {
    let m = Mutex::new(0);
    let guard = m.lock().unwrap();
    let busy = m.try_lock().is_err();
    drop(guard);
    let free = m.try_lock().is_ok();
    (busy, free)
}

// 조건이 참이 될 때까지 락을 풀고 잠든다.
fn wait_until_ready() -> bool {
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let pair2 = Arc::clone(&pair);
    let worker = thread::spawn(move || {
        let (lock, cv) = &*pair2;
        *lock.lock().unwrap() = true;
        cv.notify_one();
    });
    let (lock, cv) = &*pair;
    let mut ready = lock.lock().unwrap();
    while !*ready {
        ready = cv.wait(ready).unwrap();
    }
    let result = *ready;
    drop(ready);
    worker.join().unwrap();
    result
}

fn main() {
    println!("원자 카운터 = {}", atomic_count(4, 1000));
    println!("RwLock = {:?}", rwlock_cache());
    println!("poison = {:?}", poison_recovery());
    println!("try_lock = {:?}", try_lock_demo());
    println!("condvar = {}", wait_until_ready());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_counter_is_exact() {
        assert_eq!(atomic_count(8, 500), 4000);
    }

    #[test]
    fn rwlock_allows_many_readers_then_a_writer() {
        assert_eq!(rwlock_cache(), (4, Some(2)));
    }

    #[test]
    fn poisoned_mutex_can_be_recovered() {
        assert_eq!(poison_recovery(), (true, 42));
    }

    #[test]
    fn try_lock_does_not_block() {
        assert_eq!(try_lock_demo(), (true, true));
    }

    #[test]
    fn condvar_wakes_the_waiter() {
        assert!(wait_until_ready());
    }
}
```

```text
원자 카운터 = 4000
RwLock = (4, Some(2))
poison = (true, 42)
try_lock = (true, true)
condvar = true
```

`poison_recovery`를 실행하면 의도한 패닉 메시지(`thread '<unnamed>' panicked ... 의도한 패닉`)가 **stderr에** 나타나지만 프로그램은 정상 종료합니다. 패닉이 `join()`의 `Err`로만 전달되기 때문입니다.

### 예제 따라가기

1. **원자 카운터:** `Mutex` 예제와 같은 `4000`이지만 락과 guard가 없습니다. `fetch_add`가 읽고-더하고-쓰기를 한 번에 해 줍니다.
2. **`RwLock` 캐시:** 쓰기로 `"a"`를 넣고, 읽기 스레드 4개가 동시에 `read()`로 꺼내 `4`번 적중합니다. 이후 `write()`로 `"b"`를 넣고 읽으면 `Some(2)`입니다. `cache.write().unwrap().insert(...)`처럼 임시 guard는 문장 끝에 풀립니다.
3. **poisoning:** 스레드가 `42`를 쓴 뒤 패닉하면 `is_poisoned()`는 `true`이고, `unwrap_or_else(|e| e.into_inner())`로 guard를 되찾으면 `42`가 보입니다. 쓰는 도중 패닉하면 값이 반쯤 바뀐 상태일 수 있으니 복구 여부는 상황에 따라 판단하세요.
4. **`try_lock`:** guard를 쥔 동안은 `Err`(`busy = true`), drop한 뒤에는 `Ok`(`free = true`)입니다.
5. **`Condvar`:** 메인이 `cv.wait(ready)`로 락을 넘기고 잠들면, 워커가 `true`를 쓰고 `notify_one`을 부릅니다. 깨어난 메인은 락을 다시 얻고 `while !*ready`를 재검사합니다. 워커가 먼저 실행돼도 `ready`가 이미 `true`라 대기하지 않으므로 **알림을 놓치지 않습니다.**

## 동시성에서 자주 겪는 문제

- **데이터 레이스 vs 경쟁 조건:** 데이터 레이스(락 없는 동시 쓰기)는 안전한 Rust에서 컴파일 오류로 막힙니다. 그러나 "두 락 사이에 상태가 바뀌는" 논리적 **경쟁 조건**과 교착은 막아 주지 않습니다.
- **교착(deadlock):** 스레드 A가 락 1→2, B가 2→1 순서로 잡으면 서로 기다립니다. **락을 항상 같은 순서로 잡거나**, 락을 하나로 합치거나, `try_lock`을 쓰세요. 같은 스레드에서 같은 `Mutex`를 두 번 `lock()`해도 교착(또는 패닉)입니다.
- **guard를 오래 들고 있지 않기:** 락을 쥔 채 I/O나 `sleep`을 하면 다른 스레드가 모두 대기합니다. `{ }` 블록이나 `drop(guard)`로 범위를 좁히세요.
- **`join` 누락:** `spawn`만 하고 `join`하지 않으면 메인이 끝날 때 스레드가 중간에 끊깁니다. 결과가 필요하면 `JoinHandle`을 보관해 `join()`하세요.
- **스레드 수:** OS 스레드는 비쌉니다. CPU 바운드 작업은 코어 수(`thread::available_parallelism()`) 정도로 나누고, 수천 개 I/O 작업은 비동기(`async`)가 알맞습니다.
- **병렬 이터레이터:** 반복 계산을 쉽게 병렬화하려면 `rayon` 크레이트의 `par_iter()`를 고려하세요(표준 라이브러리 밖).

## Arc 없이 스레드에 값 넘기기: 에러와 수정

`thread::spawn`의 클로저는 호출한 함수보다 오래 살 수 있으므로 `'static` 이어야 하고, 다른 스레드로 옮겨지므로 `Send` 여야 합니다. 그래서 값을 그냥 넘기면 컴파일러가 막습니다. 아래는 흔한 세 가지 실패와 수정입니다.

### 에러 1: move 없이 지역 변수 빌리기 (E0373)

```rust,ignore
use std::thread;

fn main() {
    let data = vec![1, 2, 3];
    let h = thread::spawn(|| println!("{:?}", data));
    h.join().unwrap();
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `data`, which is owned by the current function
note: function requires argument type to outlive `'static`
help: to force the closure to take ownership of `data` (and any other referenced variables), use the `move` keyword
```

클로저가 `data`를 빌리기만 하는데, 스레드는 `main`이 끝난 뒤에도 살아 있을 수 있어서 거부됩니다. 해결은 `move`로 소유권을 넘기는 것입니다.

### 에러 2: move 후 원래 변수 사용 (E0382)

```rust,ignore
use std::thread;

fn main() {
    let data = vec![1, 2, 3];
    let h = thread::spawn(move || println!("스레드: {:?}", data));
    println!("메인: {:?}", data); // 이미 스레드로 이동됨
    h.join().unwrap();
}
```

```text
error[E0382]: borrow of moved value: `data`
help: consider cloning the value before moving it into the closure
```

소유권이 스레드로 넘어갔으므로 메인에서는 쓸 수 없습니다. 여러 스레드(또는 메인)가 같이 써야 하면 `Arc`가 필요합니다.

### 에러 3: Rc로 공유하려는 경우 (E0277)

```rust,ignore
use std::rc::Rc;
use std::thread;

fn main() {
    let data = Rc::new(vec![1, 2, 3]);
    let d = Rc::clone(&data);
    let h = thread::spawn(move || println!("{:?}", d));
    h.join().unwrap();
}
```

```text
error[E0277]: `Rc<Vec<i32>>` cannot be sent between threads safely
note: required because `d` is used within this closure
note: required by a bound in `spawn`
```

`Rc`는 참조 카운트를 원자적으로 갱신하지 않아 `Send`가 아닙니다. 스레드 간 공유에는 `Arc`를 씁니다.

### 수정본: 세 가지 방법

```rust
use std::sync::Arc;
use std::thread;

// 방법 1: 한 스레드만 쓴다면 move로 소유권을 넘긴다.
fn move_to_thread() -> usize {
    let data = vec![1, 2, 3];
    let h = thread::spawn(move || data.len());
    h.join().unwrap()
}

// 방법 2: 여러 스레드가 함께 쓴다면 Arc로 공유한다.
fn share_with_arc() -> Vec<i32> {
    let data = Arc::new(vec![1, 2, 3]);
    let handles: Vec<_> = (0..3)
        .map(|i| {
            let data = Arc::clone(&data);
            thread::spawn(move || data[i] * 10)
        })
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

// 방법 3: 스코프 스레드는 빌려도 되므로 move도 Arc도 필요 없다.
fn borrow_with_scope() -> i32 {
    let data = vec![1, 2, 3];
    thread::scope(|s| s.spawn(|| data.iter().sum::<i32>()).join().unwrap())
}

fn main() {
    println!("{}", move_to_thread());
    println!("{:?}", share_with_arc());
    println!("{}", borrow_with_scope());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three_fixes_work() {
        assert_eq!(move_to_thread(), 3);
        assert_eq!(share_with_arc(), [10, 20, 30]);
        assert_eq!(borrow_with_scope(), 6);
    }
}
```

```text
3
[10, 20, 30]
6
```

예제 따라가기:

- 방법 1: 소유자가 하나뿐이면 `Arc` 없이 `move`만으로 충분합니다.
- 방법 2: 스레드마다 `Arc::clone`을 만들어 `move`로 넘깁니다. `Arc`는 복제해도 데이터가 아니라 카운터만 늘어납니다. 값을 바꿔야 하면 `Arc<Mutex<T>>`로 바꿉니다.
- 방법 3: `thread::scope`는 스레드가 스코프 안에서 반드시 끝나므로 지역 변수를 그대로 빌릴 수 있습니다.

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
- [std::sync::RwLock](https://doc.rust-lang.org/std/sync/struct.RwLock.html)
- [std::sync::Condvar](https://doc.rust-lang.org/std/sync/struct.Condvar.html)
- [std::sync::atomic](https://doc.rust-lang.org/std/sync/atomic/index.html)
- [Rust by Example: Threads](https://doc.rust-lang.org/rust-by-example/std_misc/threads.html)
