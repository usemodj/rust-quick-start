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

## 비동기 코드에서 주의할 점

- `async` 블록 안에서 오래 걸리는 동기 계산이나 `thread::sleep`을 호출하지 마세요. 필요하면 `tokio::task::spawn_blocking`을 씁니다.
- `std::sync::MutexGuard`를 쥔 채 `.await`하면 Future가 `Send`가 아니게 되어 `tokio::spawn`에서 오류가 납니다. 락 범위를 `.await` 앞에서 끝내세요.
- 재귀 `async fn`은 `Box::pin`이 필요합니다.
- Future를 만들기만 하고 `.await`하지 않으면 실행되지 않습니다(컴파일러가 경고합니다).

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
