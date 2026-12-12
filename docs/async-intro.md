# 비동기 프로그래밍 입문

비동기(async) 프로그래밍은 "기다리는 동안 다른 일을 하는" 방식으로 많은 I/O 작업을 적은 스레드로 처리하게 해 줍니다. Rust의 `async fn`은 호출 즉시 실행되지 않고 `Future`라는 상태 기계를 반환하며, 누군가 이 Future를 `poll`해야 진행됩니다. 이 장에서는 `async`/`await`의 원리를 표준 라이브러리만으로 만든 작은 실행기(executor)로 확인하고, 실무에서 쓰는 Tokio 런타임의 사용법을 소개합니다.

## async/await와 Future

`Future` 트레이트는 표준 라이브러리에 있으며 핵심은 `poll` 하나입니다.

| 개념 | 설명 |
| --- | --- |
| `Future` | `poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Output>`을 가진 트레이트 |
| `Poll::Ready(v)` | 계산이 끝나 값 `v`가 준비됨 |
| `Poll::Pending` | 아직 준비되지 않음. 준비되면 `Waker`로 알려야 함 |
| `Context` / `Waker` | 실행기에게 "다시 poll해 달라"고 알리는 통로 |
| `async fn` | `impl Future<Output = T>`를 반환하는 함수 |
| `.await` | 다른 Future가 끝날 때까지 현재 Future의 진행을 양보 |

- Future는 **게으릅니다**. `.await`하거나 실행기에 넘기기 전에는 아무 일도 하지 않습니다.
- 표준 라이브러리에는 실행기가 **없습니다**. 그래서 Tokio, async-std, smol 같은 런타임 크레이트를 씁니다.
- `std::task::Wake` 트레이트를 구현한 `Arc<T>`는 `Waker`로 바꿀 수 있어, 간단한 실행기를 직접 만들 수 있습니다.

## Tokio 런타임 사용하기

Tokio는 가장 널리 쓰이는 비동기 런타임입니다. 외부 크레이트이므로 `Cargo.toml`에 추가해야 합니다.

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

`#[tokio::main]` 매크로는 `main`을 비동기 함수로 만들고 런타임을 자동으로 시작합니다.

```rust,ignore
use std::time::Duration;
use tokio::time::sleep;

async fn fetch(id: u32) -> String {
    sleep(Duration::from_millis(100)).await;
    format!("result-{id}")
}

#[tokio::main]
async fn main() {
    // 두 작업을 동시에 기다린다
    let (a, b) = tokio::join!(fetch(1), fetch(2));
    println!("{a}, {b}");

    // 별도 태스크로 실행
    let handle = tokio::spawn(async { fetch(3).await });
    println!("{}", handle.await.unwrap());
}
```

Tokio의 주요 도구는 다음과 같습니다.

- `tokio::spawn`: 새 태스크를 런타임에 올리고 `JoinHandle`을 반환합니다.
- `tokio::join!` / `tokio::select!`: 여러 Future를 동시에 기다리거나 먼저 끝나는 쪽을 고릅니다.
- `tokio::sync::mpsc`, `Mutex`: 비동기 환경용 채널과 락입니다.
- `tokio::time::sleep`: 스레드를 막지 않는 비동기 대기입니다. `std::thread::sleep`을 async 안에서 쓰면 런타임이 멈춥니다.
- `tokio::fs`, `tokio::net`: 비동기 파일·네트워크 I/O입니다.

## 완전한 예제

Tokio 없이 직접 만든 최소 실행기입니다. `Wake`를 구현한 구조체로 `Waker`를 만들고, Future가 끝날 때까지 `poll`을 반복합니다. `CountDown`은 몇 번 `Pending`을 돌려준 뒤 완료되는 Future이며, 그 위에 `async fn`을 올려 `.await`가 동작하는 모습을 보입니다.

```rust
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

struct CountWaker {
    wakes: AtomicUsize,
}

impl Wake for CountWaker {
    fn wake(self: Arc<Self>) {
        self.wakes.fetch_add(1, Ordering::SeqCst);
    }
}

fn block_on<F: Future>(fut: F) -> (F::Output, usize) {
    let mut fut = Box::pin(fut);
    let state = Arc::new(CountWaker { wakes: AtomicUsize::new(0) });
    let waker = Waker::from(state.clone());
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return (v, state.wakes.load(Ordering::SeqCst));
        }
    }
}

struct CountDown(u32);

impl Future for CountDown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.0 == 0 {
            Poll::Ready("liftoff")
        } else {
            self.0 -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

async fn add_later(a: i32, b: i32) -> i32 {
    CountDown(2).await;
    a + b
}

async fn pipeline() -> i32 {
    let x = add_later(1, 2).await;
    let y = add_later(x, 10).await;
    y * 2
}

fn main() {
    let (msg, wakes) = block_on(CountDown(3));
    println!("{msg} after {wakes} wakes");
    let (v, _) = block_on(pipeline());
    println!("pipeline = {v}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_wakes_each_pending() {
        assert_eq!(block_on(CountDown(3)), ("liftoff", 3));
        assert_eq!(block_on(CountDown(0)), ("liftoff", 0));
    }

    #[test]
    fn async_fn_chains() {
        assert_eq!(block_on(pipeline()).0, 26);
    }

    #[test]
    fn future_is_lazy() {
        let fut = add_later(1, 1);
        // poll하기 전에는 아무 일도 일어나지 않았다
        assert_eq!(block_on(fut).0, 2);
    }
}
```

실행하면 다음과 같이 출력됩니다.

```text
liftoff after 3 wakes
pipeline = 26
```

### 예제 해설

예제는 "실행기가 Future를 `poll`하고, Future가 `Waker`로 재호출을 요청한다"는 비동기의 전체 흐름을 40줄 남짓으로 보여 줍니다. 위에서 아래로 읽어 봅시다.

1. **`CountWaker`와 `Wake`**: `Waker`는 "이 작업을 다시 `poll`해 주세요"라는 신호를 보내는 객체입니다. 여기서는 신호가 오면 횟수만 세는 `AtomicUsize`를 갖습니다. 진짜 런타임은 `wake()`에서 작업을 실행 큐에 다시 넣습니다.
2. **`block_on`**: 가장 단순한 실행기입니다.
   - `Box::pin(fut)`: Future는 한 번 `poll`을 시작하면 메모리에서 움직이면 안 되므로(자기 참조 가능) 힙에 고정(`Pin`)합니다.
   - `Waker::from(state.clone())`: `Arc<CountWaker>`를 `Waker`로 바꿉니다. `Context`는 이 `Waker`를 Future에게 전달하는 포장입니다.
   - `loop`: `Poll::Ready(v)`가 나올 때까지 계속 `poll`합니다. 진짜 실행기는 `Pending`일 때 스레드를 재우고 `wake`가 오면 깨우지만, 이 예제는 단순화를 위해 바로 다시 `poll`합니다(바쁜 대기).
3. **`CountDown`**: 직접 구현한 Future입니다. `poll`이 불릴 때마다 카운터를 하나 줄이고, 아직 0이 아니면 `wake_by_ref()`로 "곧 다시 불러 달라"고 알린 뒤 `Pending`을 반환합니다. 0이 되면 `Ready("liftoff")`를 반환합니다. 그래서 `CountDown(3)`은 `Pending` 3번 + `Ready` 1번, 즉 `poll`이 4번 호출되고 wake는 정확히 3번 일어납니다(출력의 `3 wakes`).
4. **`add_later`와 `pipeline`**: `async fn`은 컴파일러가 만들어 주는 상태 기계입니다. `CountDown(2).await`는 "Ready가 될 때까지 `Pending`을 위로 전달한다"는 뜻입니다. `pipeline`이 `add_later`를 두 번 `.await`하면 `1 + 2 = 3`, `3 + 10 = 13`, `13 * 2 = 26`이 됩니다. 중간에 몇 번 멈추든 결과는 같습니다.

테스트 세 개도 각각 개념 하나를 확인합니다.

| 테스트 | 확인하는 것 |
| --- | --- |
| `countdown_wakes_each_pending` | `Pending`을 반환할 때마다 wake가 한 번씩 일어난다(3 → 3번, 0 → 0번) |
| `async_fn_chains` | `.await`를 여러 번 이어도 값이 그대로 전달된다(26) |
| `future_is_lazy` | `add_later(1, 1)`을 만들기만 했을 때는 실행되지 않고, `block_on`이 `poll`해야 계산된다 |

### 이 예제를 변형해 보기

- `block_on`의 `loop`에 `println!("poll")`을 넣어 `poll`이 몇 번 불리는지 세어 보세요. `CountDown(3)`이면 4번입니다.
- `pipeline`에서 `.await`를 빼면 `x`가 `i32`가 아니라 Future가 되어 컴파일 에러가 납니다. `async fn`의 반환값이 Future라는 사실을 확인할 수 있습니다.
- `CountDown`의 `wake_by_ref()` 줄을 지우면 이 단순 실행기는 `Pending` 후 계속 `poll`하므로 동작하지만, 진짜 런타임에서는 깨워 주는 사람이 없어 **영원히 멈춥니다.** `Pending`을 반환하려면 반드시 `Waker`를 등록해야 한다는 규칙의 이유입니다.

## Tokio 예제 해설

앞의 Tokio 코드(`fetch`, `join!`, `spawn`)를 하나씩 풀어 봅니다.

- `#[tokio::main]`은 `main`을 일반 함수로 바꾸고 안에서 런타임을 만든 뒤 `block_on`으로 본문을 실행해 줍니다. 위에서 직접 만든 `block_on`의 실전 버전입니다.
- `fetch`는 `sleep(100ms).await` 동안 스레드를 점유하지 않습니다. 대기 중 런타임은 다른 태스크를 실행합니다.
- `tokio::join!(fetch(1), fetch(2))`는 두 Future를 **같은 태스크 안에서 번갈아 `poll`** 하므로 합쳐서 약 100ms에 끝납니다. 순차로 `.await`하면 약 200ms가 걸립니다.
- `tokio::spawn`은 Future를 **독립 태스크**로 올립니다. 반환된 `JoinHandle`을 `.await`하면 결과를 받고, 태스크가 패닉하면 `Err`가 됩니다. spawn된 Future는 `Send + 'static`이어야 해서 지역 변수를 빌려 쓸 수 없습니다(소유권을 넘기려면 `move`).

### 순차 실행과 동시 실행 비교

```rust,ignore
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn work(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{name} 완료")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let a = work("A", 100).await;
    let b = work("B", 100).await; // A가 끝난 뒤에 시작
    println!("순차: {a}, {b} ({}ms)", start.elapsed().as_millis());

    let start = Instant::now();
    let (a, b) = tokio::join!(work("A", 100), work("B", 100));
    println!("동시: {a}, {b} ({}ms)", start.elapsed().as_millis());
}
```

순차는 약 200ms, 동시는 약 100ms가 나옵니다. 비동기의 이득은 이렇게 **기다리는 시간을 겹치는 것**에서 나옵니다. 계산 위주 작업은 스레드를 쓰는 편이 낫습니다.

### select!, 채널, 타임아웃

```rust,ignore
use std::time::Duration;
use tokio::{sync::mpsc, time::{sleep, timeout}};

#[tokio::main]
async fn main() {
    // 1. 채널: 생산자 태스크가 값을 보내고 소비자가 받는다
    let (tx, mut rx) = mpsc::channel::<u32>(8);
    for id in 0..3 {
        let tx = tx.clone();
        tokio::spawn(async move {
            sleep(Duration::from_millis(50 * (3 - id) as u64)).await; // id가 클수록 먼저 도착
            tx.send(id).await.unwrap();
        });
    }
    drop(tx); // 원본 송신자를 닫아야 rx가 끝난다
    while let Some(id) = rx.recv().await {
        println!("받음: {id}");
    }

    // 2. select!: 먼저 끝나는 쪽만 선택
    tokio::select! {
        _ = sleep(Duration::from_millis(50)) => println!("타이머가 먼저"),
        _ = sleep(Duration::from_millis(500)) => println!("느린 쪽"),
    }

    // 3. 타임아웃
    let r = timeout(Duration::from_millis(50), sleep(Duration::from_secs(5))).await;
    println!("타임아웃: {}", r.is_err());
}
```

- 스레드 채널(`std::sync::mpsc`)과 달리 `send`와 `recv`가 `.await`를 씁니다. 대기 중에도 스레드를 막지 않습니다.
- 모든 송신자(`tx`와 그 복제본)가 사라져야 `recv()`가 `None`을 반환합니다. 원본 `tx`를 `drop`하지 않으면 루프가 끝나지 않는 것이 가장 흔한 실수입니다.
- `select!`는 먼저 끝난 갈래만 실행하고 **나머지 Future는 버립니다**(취소). 취소되어도 안전한지(중간 상태가 남지 않는지) 생각하며 써야 합니다.
- `timeout`은 제한 시간 안에 끝나지 않으면 `Err(Elapsed)`를 반환하고 Future를 버립니다.

## 비동기 코드에서 주의할 점

- `async` 블록 안에서 오래 걸리는 동기 계산이나 `thread::sleep`을 호출하지 마세요. 필요하면 `tokio::task::spawn_blocking`을 씁니다.
- `std::sync::MutexGuard`를 쥔 채 `.await`하면 Future가 `Send`가 아니게 되어 `tokio::spawn`에서 오류가 납니다. 락 범위를 `.await` 앞에서 끝내세요.
- 재귀 `async fn`은 `Box::pin`이 필요합니다.
- Future를 만들기만 하고 `.await`하지 않으면 실행되지 않습니다(컴파일러가 경고합니다).

### 락을 쥔 채 .await하면 생기는 에러

```rust,ignore
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() {
    let data = Arc::new(Mutex::new(0));
    let d = data.clone();
    tokio::spawn(async move {
        let mut guard = d.lock().unwrap();
        *guard += 1;
        tokio::time::sleep(std::time::Duration::from_millis(10)).await; // 에러
    });
}
```

```text
error: future cannot be sent between threads safely
  = help: within `{async block}`, the trait `Send` is not implemented for `MutexGuard<'_, i32>`
  = note: `MutexGuard` is held across this await point
```

`std::sync::MutexGuard`는 `Send`가 아닌데 `.await` 지점을 넘어 살아 있으면 Future 전체가 `Send`가 아니게 됩니다. 락 범위를 블록으로 좁혀 `.await` 전에 해제하면 해결됩니다.

```rust,ignore
tokio::spawn(async move {
    {
        let mut guard = d.lock().unwrap();
        *guard += 1;
    } // 여기서 락 해제
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
});
```

락을 쥔 채 꼭 기다려야 한다면 `tokio::sync::Mutex`를 쓰고 `.lock().await`합니다.

### 블로킹 작업은 spawn_blocking으로

```rust,ignore
#[tokio::main]
async fn main() {
    let sum = tokio::task::spawn_blocking(|| (1..=50_000_000u64).sum::<u64>())
        .await
        .unwrap();
    println!("{sum}");
}
```

오래 걸리는 계산이나 동기 파일·DB 호출은 전용 스레드 풀에서 실행하고 결과만 `.await`합니다. 그대로 async 안에서 실행하면 그 스레드의 다른 태스크가 모두 멈춥니다.

## PowerShell에서 테스트

위의 plain `rust` 예제를 `async_intro.rs`로 저장했다면 다음과 같이 실행합니다. Tokio 예제는 `cargo run`으로 실행합니다.

```powershell
rustc --edition=2024 async_intro.rs -o async_intro.exe
.\async_intro.exe
rustc --edition=2024 --test async_intro.rs -o async_intro_test.exe
.\async_intro_test.exe
cargo add tokio --features full
cargo run
```

## 참고 자료

- [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/)
- [Tokio 튜토리얼](https://tokio.rs/tokio/tutorial)
- [std::future::Future](https://doc.rust-lang.org/std/future/trait.Future.html)
- [std::task::Wake](https://doc.rust-lang.org/std/task/trait.Wake.html)
- [The Rust Book: Async and Await](https://doc.rust-lang.org/book/ch17-00-async-await.html)
