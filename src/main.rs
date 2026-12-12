mod diagrams;
mod markdown;

use axum::{
    Router,
    extract::{Path, RawQuery},
    http::{StatusCode, header},
    response::{Html, IntoResponse},
    routing::get,
};

struct Document {
    slug: &'static str,
    title: &'static str,
    category: &'static str,
    description: &'static str,
    markdown: &'static str,
}

const CATEGORIES: [&str; 7] = [
    "1부. 시작하기",
    "2부. 프로그래밍 기본 개념",
    "3부. Rust의 핵심 개념",
    "4부. 더 깊이 이해하기",
    "5부. 동시성과 실전",
    "6부. 고급 기능",
    "부록",
];

macro_rules! doc {
    ($slug:literal, $title:literal, $category:expr, $description:literal) => {
        Document {
            slug: $slug,
            title: $title,
            category: CATEGORIES[$category],
            description: $description,
            markdown: include_str!(concat!("../docs/", $slug, ".md")),
        }
    };
}

static DOCUMENTS: &[Document] = &[
    doc!("intro", "1. Rust 소개", 0, "Rust란 무엇이고 왜 배우는가"),
    doc!("install", "2. Rust 설치", 0, "rustup으로 설치하고 편집기를 설정하기"),
    doc!("hello-world", "3. Hello, World!", 0, "첫 프로그램과 rustc 컴파일"),
    doc!("cargo", "4. Cargo 사용법", 0, "빌드 시스템이자 패키지 관리자 Cargo"),
    doc!("variables", "5. 변수와 가변성", 1, "let, mut, const, 섀도잉"),
    doc!("types", "6. 데이터 타입", 1, "스칼라·복합 타입과 타입 변환"),
    doc!("functions", "7. 함수와 주석", 1, "함수, 문과 식, 문서 주석"),
    doc!("control-flow", "8. 제어 흐름", 1, "if, loop, while, for"),
    doc!("input-output", "9. 입출력과 숫자 맞추기", 1, "표준 입력, 포맷 출력, 실습 게임"),
    doc!("ownership", "10. 소유권", 2, "스택과 힙, 이동, Clone과 Copy"),
    doc!("borrowing", "11. 참조와 빌림", 2, "불변·가변 참조와 빌림 규칙"),
    doc!("slices", "12. 슬라이스", 2, "문자열 슬라이스와 배열 슬라이스"),
    doc!("structs", "13. 구조체", 2, "구조체, 메서드, 연관 함수"),
    doc!("enums", "14. 열거형과 패턴 매칭", 2, "enum, Option, match"),
    doc!("patterns", "14-1. 패턴과 매칭 심화", 2, "패턴 문법, 구조 분해, 슬라이스 패턴, let else"),
    doc!("modules", "15. 모듈 시스템", 2, "패키지, 크레이트, 모듈, pub과 use"),
    doc!("collections", "16. 컬렉션", 2, "Vec, String, HashMap"),
    doc!("error-handling", "17. 오류 처리", 2, "panic!, Result, ? 연산자"),
    doc!("testing", "18. 테스트 작성하기", 2, "단위·통합·문서 테스트, 구조와 작성 요령"),
    doc!("generics", "19. 제네릭", 3, "제네릭 함수·타입과 단형성화"),
    doc!("traits", "20. 트레이트", 3, "트레이트 정의, 바운드, dyn Trait"),
    doc!("trait-objects-vs-generics", "20-1. 트레이트 객체와 제네릭 바운드", 3, "정적·동적 디스패치, 객체 안전성, 선택 기준"),
    doc!("lifetimes", "21. 라이프타임", 3, "참조의 유효 범위 표기"),
    doc!("closures-iterators", "22. 클로저와 이터레이터", 3, "Fn 계열, Iterator와 어댑터"),
    doc!("smart-pointers", "23. 스마트 포인터", 3, "Box, Rc, RefCell, Drop, Weak"),
    doc!("oop", "24. 객체지향 프로그래밍", 3, "캡슐화, 합성, 다형성, 상태 패턴"),
    doc!("oop-advanced", "24-1. 객체지향 심화", 3, "비교표, 슈퍼트레이트, Any, 전략·커맨드 패턴"),
    doc!("concurrency", "25. 동시성", 4, "스레드, 채널, Arc와 Mutex"),
    doc!("async-intro", "26. 비동기 프로그래밍 입문", 4, "async/await, Future, Tokio"),
    doc!("crates", "27. 유용한 크레이트", 4, "serde, rand, clap, reqwest"),
    doc!("workspace-publish", "28. 워크스페이스와 crates.io 배포", 4, "워크스페이스, 메타데이터, cargo publish, yank"),
    doc!("project", "29. 실전 프로젝트", 4, "CLI 도구, axum 웹 서버, 배포"),
    doc!("unsafe-rust", "30. 안전하지 않은 Rust", 5, "원시 포인터, unsafe 함수, FFI, static mut, Miri"),
    doc!("macros", "31. 매크로", 5, "macro_rules!, 반복 패턴, 위생성, 절차적 매크로"),
    doc!("appendix-keywords", "부록 A. 키워드 정리", 5, "Rust 예약어와 용도"),
    doc!("appendix-operators", "부록 B. 연산자와 기호", 5, "연산자와 기호 한눈에 보기"),
    doc!("appendix-derive", "부록 C. derive 트레이트", 5, "자주 쓰는 derive 트레이트"),
    doc!("appendix-errors", "부록 D. 컴파일러 오류 읽기", 5, "오류 메시지 읽는 법"),
    doc!("appendix-resources", "부록 E. 학습 자료", 5, "The Rust Book, Rust by Example 등"),
    doc!("appendix-glossary", "부록 F. 용어 사전", 5, "한영 용어 대조"),
];

fn app() -> Router {
    Router::new()
        .route("/", get(home))
        .route("/docs/{slug}", get(document))
        .route("/search", get(search_documents))
        .route("/style.css", get(stylesheet))
        .route("/theme.js", get(theme_script))
        .route("/sidebar.js", get(sidebar_script))
        .route("/copy-code.js", get(copy_code_script))
        .route("/highlight.js", get(|| async { script(include_str!("highlight.js")) }))
        .route("/doc-extras.js", get(|| async { script(include_str!("doc-extras.js")) }))
        .route("/progress.js", get(|| async { script(include_str!("progress.js")) }))
        .route("/track.js", get(|| async { script(include_str!("track.js")) }))
        .route("/assets/{filename}", get(diagram))
        .fallback(not_found)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. .env 파일을 읽어 프로세스 환경 변수로 로드
    // (로컬에 .env 파일이 없거나 선택적일 때는 .ok()로 무시할 수도 있음)
    let _ = dotenvy::dotenv();    
    let host = std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1".into());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into()).parse::<u16>()?;
    let address = format!("{}:{}", host, port);
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("Rust Quick Start: http://{}", listener.local_addr()?);
    axum::serve(listener, app()).await?;
    Ok(())
}

async fn home() -> Html<String> {
    let mut cards = String::new();
    for (part, category) in CATEGORIES.iter().enumerate() {
        let group: Vec<_> = DOCUMENTS
            .iter()
            .enumerate()
            .filter(|(_, doc)| doc.category == *category)
            .collect();
        cards.push_str(&format!(
            "<section class=\"part-group\"><div class=\"part-head\"><span class=\"part-number\">{:02}</span><h3 class=\"part-title\">{}</h3><span class=\"part-progress\">0 / {} 완료</span></div><div class=\"part-bar\" aria-hidden=\"true\"><span></span></div><div class=\"cards\">",
            part + 1,
            category,
            group.len()
        ));
        for (index, doc) in group {
            cards.push_str(&format!(
                "<a class=\"card\" href=\"/docs/{}\" data-slug=\"{}\" data-search=\"{} {} {}\"><span class=\"card-top\"><span class=\"card-number\">{:02}</span><span class=\"card-arrow\" aria-hidden=\"true\">↗</span></span><span class=\"card-category\">{}</span><h3>{}</h3><p>{}</p><span class=\"card-link\">문서 읽기 <span aria-hidden=\"true\">→</span></span></a>",
                doc.slug, doc.slug, doc.title, doc.category, doc.description, index + 1, doc.category, doc.title, doc.description
            ));
        }
        cards.push_str("</div></section>");
    }    let count = format!("{:02}", DOCUMENTS.len());
    let content = format!(
        r##"
        <section class="hero"><div class="hero-copy"><span class="eyebrow"><span class="dot"></span> RUST STUDY GUIDE</span>
        <h1>Rust 입문부터<br><em>실전까지.</em></h1>
        <p>설치와 Cargo, 소유권, 트레이트, 객체지향, 동시성까지. 예제를 직접 실행하고 테스트하며 Rust를 익혀보세요.</p>
        <div class="hero-actions"><a class="button primary" href="/docs/intro">학습 시작하기 <span aria-hidden="true">↗</span></a><a class="button secondary" href="#topics">전체 주제 보기 <span aria-hidden="true">↓</span></a></div></div>
        <div class="hero-art" aria-hidden="true"><div class="art-label">THE BUILDING BLOCKS <span>01 — {count}</span></div><div class="art-code"><div><i></i><i></i><i></i></div><p><span>let</span> curiosity = <b>vec!</b>[</p><p class="indent">"소유권",</p><p class="indent">"트레이트",</p><p class="indent">"Rust 🦀",</p><p>];</p></div><div class="art-footer"><span>LEARN BY BUILDING</span><strong>RUST / 101</strong></div></div></section>
        <section class="topics" id="topics"><div class="section-heading"><div><span class="eyebrow muted">EXPLORE THE NOTES</span><h2>무엇을 배워볼까요?</h2><p>필요한 주제부터 편하게 시작하세요.</p></div><span class="count">{count}개의 학습 노트</span></div><p id="progress-summary" class="progress-summary" aria-live="polite"></p>
        <label class="search"><span aria-hidden="true">⌕</span><input id="search" type="search" placeholder="주제 검색하기 (예: Cargo, 소유권)" aria-label="주제 검색"></label>
        <div class="parts">{cards}</div><p id="no-results" class="no-results" hidden>검색 결과가 없습니다. 다른 검색어를 입력해 보세요.</p></section>
        <section class="note"><span class="note-icon">✳</span><div><strong>직접 실행하며 배워보세요.</strong><p>모든 노트에는 설명과 함께 실행 가능한 예제, 테스트, 참고자료가 담겨 있습니다.</p></div></section>
        <script>const s=document.querySelector('#search');const cards=[...document.querySelectorAll('.card')];s.addEventListener('input',()=>{{const q=s.value.trim().toLowerCase();let n=0;cards.forEach(c=>{{const match=c.dataset.search.toLowerCase().includes(q);c.hidden=!match;if(match)n++}});document.querySelectorAll('.part-group').forEach(g=>{{g.hidden=![...g.querySelectorAll('.card')].some(c=>!c.hidden)}});document.querySelector('#no-results').hidden=n!==0}});</script><script src="/progress.js" defer></script>
    "##
    );
    Html(layout("홈", &content, None))
}

// Decode the query parameter from an HTML GET form without accepting invalid UTF-8.
fn search_query(raw: Option<&str>) -> Result<String, &'static str> {
    let encoded = raw
        .unwrap_or("")
        .split('&')
        .find_map(|part| {
            let (key, value) = part.split_once('=').unwrap_or((part, ""));
            (key == "q").then_some(value)
        })
        .unwrap_or("");
    let bytes = encoded.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    fn hex(value: u8) -> Option<u8> {
        match value {
            b'0'..=b'9' => Some(value - b'0'),
            b'a'..=b'f' => Some(value - b'a' + 10),
            b'A'..=b'F' => Some(value - b'A' + 10),
            _ => None,
        }
    }
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            b'%' => {
                let high = bytes.get(index + 1).and_then(|b| hex(*b));
                let low = bytes.get(index + 2).and_then(|b| hex(*b));
                match (high, low) {
                    (Some(high), Some(low)) => decoded.push(high * 16 + low),
                    _ => return Err("잘못된 검색어 인코딩입니다."),
                }
                index += 3;
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    let query = String::from_utf8(decoded).map_err(|_| "잘못된 검색어 인코딩입니다.")?;
    let query = query.trim();
    if query.chars().count() > 200 {
        return Err("검색어는 200자 이내로 입력해 주세요.");
    }
    Ok(query.to_owned())
}

fn matches_document(doc: &Document, query: &str) -> bool {
    let text = format!(
        "{} {} {} {}",
        doc.title, doc.category, doc.description, doc.markdown
    )
    .to_lowercase();
    query
        .split_whitespace()
        .all(|word| text.contains(&word.to_lowercase()))
}

// Select a readable body line, preferring the one containing the most query words.
// Keep an index map so Unicode lowercase expansions cannot break snippet boundaries.
fn body_preview(markdown: &str, query: &str) -> Option<String> {
    const MAX_CHARS: usize = 160;
    const LEADING_CONTEXT: usize = 35;
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let mut best: Option<(usize, usize, Vec<char>)> = None;

    for line in markdown.lines() {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with('#')
            || line.starts_with("```")
            || line.starts_with("![")
        {
            continue;
        }
        let line = line.strip_prefix("- ").unwrap_or(line).replace('`', "");
        let chars: Vec<char> = line.chars().collect();
        if chars.is_empty() {
            continue;
        }
        let mut normalized = String::new();
        let mut offsets = Vec::new();
        for (index, ch) in chars.iter().enumerate() {
            for lower in ch.to_lowercase() {
                normalized.push(lower);
                offsets.push(index);
            }
        }
        let mut score = 0;
        let mut focus = None;
        for word in &words {
            if let Some(byte_index) = normalized.find(word) {
                score += 1;
                let lower_index = normalized[..byte_index].chars().count();
                let original_index = offsets.get(lower_index).copied().unwrap_or(0);
                focus = Some(focus.map_or(original_index, |old: usize| old.min(original_index)));
            }
        }
        if best
            .as_ref()
            .is_none_or(|(best_score, _, _)| score > *best_score)
        {
            best = Some((score, focus.unwrap_or(0), chars));
        }
    }

    let (_, focus, chars) = best?;
    let start = focus.saturating_sub(LEADING_CONTEXT);
    let end = (start + MAX_CHARS).min(chars.len());
    let mut preview: String = chars[start..end].iter().collect();
    if start > 0 {
        preview.insert(0, '…');
    }
    if end < chars.len() {
        preview.push('…');
    }
    Some(preview)
}

async fn search_documents(RawQuery(raw): RawQuery) -> (StatusCode, Html<String>) {
    let query = match search_query(raw.as_deref()) {
        Ok(query) => query,
        Err(message) => {
            let content = format!(
                "<section class=\"search-results\"><h1>검색할 수 없습니다</h1><p>{}</p><a href=\"/\">전체 주제 보기 →</a></section>",
                markdown::escape(message)
            );
            return (
                StatusCode::BAD_REQUEST,
                Html(layout("검색 오류", &content, None)),
            );
        }
    };
    let mut content = String::from(
        "<section class=\"search-results\"><span class=\"eyebrow\">SEARCH THE NOTES</span><h1>문서 검색</h1>",
    );
    if query.is_empty() {
        content.push_str("<p>상단 검색창에 찾고 싶은 내용을 입력해 주세요.</p>");
    } else {
        let results: Vec<_> = DOCUMENTS
            .iter()
            .filter(|doc| matches_document(doc, &query))
            .collect();
        content.push_str(&format!(
            "<p><strong>{}</strong> 검색 결과 {}개</p>",
            markdown::escape(&query),
            results.len()
        ));
        if results.is_empty() {
            content.push_str("<p>일치하는 문서가 없습니다. 다른 검색어를 입력해 보세요.</p>");
        } else {
            content.push_str("<div class=\"results-list\">");
            for doc in results {
                let preview = body_preview(doc.markdown, &query)
                    .unwrap_or_else(|| doc.description.to_owned());
                content.push_str(&format!("<a class=\"result-card\" href=\"/docs/{}\"><span>{}</span><h2>{}</h2><p>{}</p><p class=\"result-preview\">{}</p><strong>문서 읽기 →</strong></a>", markdown::escape(doc.slug), markdown::escape(doc.category), markdown::escape(doc.title), markdown::escape(doc.description), markdown::escape(&preview)));
            }
            content.push_str("</div>");
        }
    }
    content.push_str("</section>");
    (
        StatusCode::OK,
        Html(layout("문서 검색", &content, Some(&query))),
    )
}

async fn document(Path(slug): Path<String>) -> impl IntoResponse {
    match DOCUMENTS.iter().find(|doc| doc.slug == slug) {
        Some(doc) => {
            let index = DOCUMENTS
                .iter()
                .position(|item| item.slug == doc.slug)
                .unwrap();
            let navigation = document_navigation(index);
            let content = format!(
                "<div class=\"doc-layout\"><div class=\"doc-navigation\"><div class=\"doc-toolbar\"><button id=\"sidebar-toggle\" class=\"sidebar-toggle\" type=\"button\" aria-controls=\"docs-sidebar\" aria-expanded=\"true\" hidden>메뉴 접기</button></div>{}</div><article class=\"article\"><div class=\"breadcrumbs\"><a href=\"/\">홈</a><span>/</span><span>{}</span></div><div class=\"doc-label\"><span class=\"dot\"></span> {} · 학습 노트 {:02}</div><div class=\"markdown\">{}</div>{}</article></div><script src=\"/sidebar.js\" defer></script><script src=\"/copy-code.js\" defer></script><script src=\"/highlight.js\" defer></script><script src=\"/doc-extras.js\" defer></script><script src=\"/progress.js\" defer></script>",
                sidebar(Some(doc.slug)),
                doc.category,
                doc.category,
                index + 1,
                markdown::render(doc.markdown),
                navigation
            );
            (StatusCode::OK, Html(layout(doc.title, &content, None)))
        }
        None => not_found().await,
    }
}

fn document_navigation(index: usize) -> String {
    let previous = index.checked_sub(1).and_then(|i| DOCUMENTS.get(i))
        .map(|doc| format!("<a class=\"next previous\" href=\"/docs/{}\"><span>이전 학습 노트</span><strong>← {}</strong></a>", doc.slug, doc.title))
        .unwrap_or_else(|| "<a class=\"next previous\" href=\"/\"><span>학습 시작</span><strong>← 전체 주제 보기</strong></a>".into());
    let next = DOCUMENTS.get(index + 1)
        .map(|doc| format!("<a class=\"next\" href=\"/docs/{}\"><span>다음 학습 노트</span><strong>{} →</strong></a>", doc.slug, doc.title))
        .unwrap_or_else(|| "<a class=\"next\" href=\"/\"><span>모든 학습 완료</span><strong>전체 주제 보기 →</strong></a>".into());
    format!("<nav class=\"doc-nav\" aria-label=\"학습 노트 이동\">{previous}{next}</nav>")
}

fn script(source: &'static str) -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        source,
    )
}

async fn stylesheet() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("style.css"),
    )
}

async fn theme_script() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("theme.js"),
    )
}

async fn sidebar_script() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("sidebar.js"),
    )
}

async fn copy_code_script() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("copy-code.js"),
    )
}

async fn diagram(Path(filename): Path<String>) -> impl IntoResponse {
    match diagrams::get(&format!("/assets/{filename}")) {
        Some(svg) => (
            [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
            svg,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}


async fn not_found() -> (StatusCode, Html<String>) {
    let content = "<section class=\"missing\"><span class=\"eyebrow\">404 / NOT FOUND</span><h1>페이지를 찾을 수 없어요.</h1><p>주소를 확인하거나 학습 노트로 돌아가 보세요.</p><a class=\"button primary\" href=\"/\">홈으로 돌아가기 →</a></section>";
    (
        StatusCode::NOT_FOUND,
        Html(layout("페이지를 찾을 수 없습니다", content, None)),
    )
}

fn sidebar(active: Option<&str>) -> String {
    let mut result = String::from(
        "<aside id=\"docs-sidebar\" class=\"sidebar\" aria-label=\"학습 노트 메뉴\"><a class=\"back-link\" href=\"/\">← 전체 주제</a><p class=\"side-title\">학습 노트</p>",
    );
    for category in CATEGORIES {
        result.push_str(&format!("<p class=\"side-category\">{category}</p>"));
        for doc in DOCUMENTS.iter().filter(|doc| doc.category == category) {
            let current = if active == Some(doc.slug) {
                " class=\"active\" aria-current=\"page\""
            } else {
                ""
            };
            result.push_str(&format!(
                "<a href=\"/docs/{}\"{}>{}</a>",
                doc.slug, current, doc.title
            ));
        }
    }
    result.push_str("<div class=\"side-bottom\">한 줄씩, 차근차근.<br><strong>Keep learning.</strong></div></aside>");
    result
}

fn layout(title: &str, content: &str, search_query: Option<&str>) -> String {
    let search_value = markdown::escape(search_query.unwrap_or(""));
    format!(
        r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="description" content="Rust 입문부터 실전까지 한국어 튜토리얼"><title>{} | Rust Quick Start</title><script src="/theme.js"></script><link rel="stylesheet" href="/style.css"><script src="/track.js" defer></script></head><body><header class="header"><div class="header-inner"><a class="brand brand-logo" href="https://www.cozysoft.kr" target="_blank" rel="noopener noreferrer" aria-label="CozySoft"><img src="/assets/cozysoft-logo.svg" alt="CozySoft" width="110" height="32"></a><form class="header-search" action="/search" method="get" role="search"><label class="sr-only" for="global-search">문서 검색</label><input id="global-search" type="search" name="q" placeholder="문서 검색" value="{search_value}" maxlength="200"><button type="submit">검색</button></form><div class="theme-control"><label class="sr-only" for="theme-select">화면 테마</label><select id="theme-select" aria-label="화면 테마"><option value="light">밝은 테마</option><option value="dark">어두운 테마</option><option value="sepia">따뜻한 테마</option><option value="ocean">오션 (밝은 파랑)</option><option value="lavender">라벤더 (밝은 보라)</option><option value="midnight">미드나이트 (어두운 파랑)</option><option value="dracula">드라큘라 (어두운 보라)</option></select></div><nav aria-label="주 메뉴"><a href="/#topics">학습 노트</a><a href="https://doc.rust-lang.org/book/" target="_blank" rel="noopener noreferrer">Rust 공식 문서 ↗</a></nav></div></header><main>{}</main><footer><div><a class="brand footer-brand brand-logo" href="https://www.cozysoft.kr" target="_blank" rel="noopener noreferrer" aria-label="CozySoft"><img src="/assets/cozysoft-logo.svg" alt="CozySoft" width="110" height="32"></a><p>Rust 입문부터 실전까지.</p></div><span>BUILT FOR CURIOUS MINDS · RUST</span></footer></body></html>"#,
        markdown::escape(title),
        content
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn home_lists_all_documents_and_updates_the_count() {
        let html = home().await.0;
        assert!(html.contains(&format!("{:02}개의 학습 노트", DOCUMENTS.len())));
        for doc in DOCUMENTS {
            assert!(html.contains(&format!("href=\"/docs/{}\"", doc.slug)));
        }
        assert_eq!(html.matches("class=\"part-group\"").count(), CATEGORIES.len());
    }

    #[test]
    fn preview_prefers_matching_body_and_handles_unicode_and_long_lines() {
        let source = format!(
            "# 제목\n첫 문단입니다.\n{}이진 탐색 목표{}\n",
            "앞".repeat(180),
            "뒤".repeat(180)
        );
        let preview = body_preview(&source, "탐색").unwrap();
        assert!(preview.contains("이진 탐색 목표"));
        assert!(preview.starts_with('…') && preview.ends_with('…'));
        assert!(preview.chars().count() <= 162);
        assert_eq!(
            body_preview("# 제목\n\n- 본문 내용\n", "제목만"),
            Some("본문 내용".into())
        );
        assert_eq!(body_preview("# 제목\n```rust\n```\n", "제목"), None);
        let mixed = format!("{}İstanbul 결과", "가".repeat(100));
        assert!(
            body_preview(&mixed, "İSTANBUL")
                .unwrap()
                .contains("İstanbul")
        );
    }

    #[test]
    fn preview_is_escaped_before_insertion_into_html() {
        let preview = body_preview("# 제목\n본문 <script>alert('x')</script>", "script").unwrap();
        let escaped = markdown::escape(&preview);
        assert!(!escaped.contains("<script>"));
        assert!(escaped.contains("&lt;script&gt;"));
    }

    #[test]
    fn search_query_decodes_form_encoding_and_rejects_bad_input() {
        assert_eq!(
            search_query(Some("other=1&q=%EA%B2%80%EC%83%89+Vec")),
            Ok("검색 Vec".to_owned())
        );
        assert_eq!(search_query(Some("q=%26%2B")), Ok("&+".to_owned()));
        assert_eq!(search_query(None), Ok(String::new()));
        assert!(search_query(Some("q=%GG")).is_err());
        assert!(search_query(Some("q=%FF")).is_err());
        assert!(search_query(Some(&format!("q={}", "a".repeat(201)))).is_err());
    }

    #[tokio::test]
    async fn search_matches_title_and_body_and_handles_empty_or_unsafe_queries() {
        let (_, Html(title)) = search_documents(RawQuery(Some("q=Cargo".into()))).await;
        assert!(title.contains("class=\"result-card\" href=\"/docs/cargo\""));
        let (_, Html(body)) = search_documents(RawQuery(Some("q=mpsc".into()))).await;
        assert!(body.contains("class=\"result-card\" href=\"/docs/concurrency\""));
        assert!(body.contains("class=\"result-preview\""));
        let (_, Html(empty)) = search_documents(RawQuery(None)).await;
        assert!(empty.contains("찾고 싶은 내용을 입력"));
        let (_, Html(none)) = search_documents(RawQuery(Some("q=unfindable_123456789".into()))).await;
        assert!(none.contains("일치하는 문서가 없습니다"));
        let (_, Html(escaped)) = search_documents(RawQuery(Some("q=%3Cscript%3E".into()))).await;
        assert!(!escaped.contains("<script>"));
        assert!(escaped.contains("&lt;script&gt;"));
        let (status, _) = search_documents(RawQuery(Some("q=%FF".into()))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn document_sidebar_toggle_has_accessible_progressive_markup() {
        let response = document(Path("intro".to_owned())).await.into_response();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let html = std::str::from_utf8(&bytes).unwrap();
        assert!(html.contains("<aside id=\"docs-sidebar\" class=\"sidebar\""));
        assert!(html.contains("aria-controls=\"docs-sidebar\" aria-expanded=\"true\" hidden"));
        assert!(html.contains("<script src=\"/sidebar.js\" defer></script>"));
        let script = sidebar_script().await.into_response();
        assert_eq!(
            script.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/javascript; charset=utf-8"
        );
    }

    #[tokio::test]
    async fn document_loads_copy_code_script() {
        let response = document(Path("intro".to_owned())).await.into_response();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let html = std::str::from_utf8(&bytes).unwrap();
        assert!(html.contains("<pre><code"));
        assert!(html.contains("<script src=\"/copy-code.js\" defer></script><script src=\"/highlight.js\" defer></script><script src=\"/doc-extras.js\" defer></script><script src=\"/progress.js\" defer></script>"));
        let script = copy_code_script().await.into_response();
        assert_eq!(
            script.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/javascript; charset=utf-8"
        );
    }

    #[tokio::test]
    async fn theme_controls_and_script_are_available() {
        let html = layout("문서", "본문", None);
        assert!(html.contains("<script src=\"/theme.js\"></script>"));
        assert!(html.contains("id=\"theme-select\""));
        for theme in ["light", "dark", "sepia"] {
            assert!(html.contains(&format!("value=\"{theme}\"")));
        }
        let response = theme_script().await.into_response();
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/javascript; charset=utf-8"
        );
    }

    #[test]
    fn header_search_is_available_on_document_layouts() {
        let html = layout("문서", "본문", None);
        assert!(html.contains("action=\"/search\" method=\"get\""));
        assert!(html.contains("name=\"q\""));
        assert!(!html.contains("value=\"vec\""));
    }

    #[test]
    fn navigation_links_to_adjacent_documents_and_home_at_boundaries() {
        let first = document_navigation(0);
        assert!(first.contains("class=\"next previous\" href=\"/\""));
        assert!(first.contains(&format!(
            "class=\"next\" href=\"/docs/{}\"",
            DOCUMENTS[1].slug
        )));

        for index in 1..DOCUMENTS.len() - 1 {
            let html = document_navigation(index);
            assert!(html.contains(&format!(
                "class=\"next previous\" href=\"/docs/{}\"",
                DOCUMENTS[index - 1].slug
            )));
            assert!(html.contains(&format!(
                "class=\"next\" href=\"/docs/{}\"",
                DOCUMENTS[index + 1].slug
            )));
        }

        let last = document_navigation(DOCUMENTS.len() - 1);
        assert!(last.contains(&format!(
            "class=\"next previous\" href=\"/docs/{}\"",
            DOCUMENTS[DOCUMENTS.len() - 2].slug
        )));
        assert!(last.contains("class=\"next\" href=\"/\""));
    }

    #[test]
    fn documents_have_unique_slugs_and_required_sections() {
        for (i, doc) in DOCUMENTS.iter().enumerate() {
            assert!(!DOCUMENTS[..i].iter().any(|other| other.slug == doc.slug));
            assert!(doc.markdown.starts_with('#'));
            assert!(doc.markdown.contains("```rust"));
            assert!(doc.markdown.contains("#[cfg(test)]"));
            assert!(doc.markdown.contains("https://"));
        }
    }

    #[test]
    fn markdown_examples_compile_and_pass_their_tests() {
        use std::{fs, process::Command};
        let dir = std::env::temp_dir().join(format!("rust-study-examples-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temporary example directory");
        for doc in DOCUMENTS {
            let normalized = doc.markdown.replace("\r\n", "\n");
            let blocks: Vec<_> = normalized.split("```rust\n").skip(1).collect();
            assert!(
                !blocks.is_empty(),
                "{} must contain a Rust example",
                doc.slug
            );
            for (index, block) in blocks.into_iter().enumerate() {
                let (code, _) = block
                    .split_once("```")
                    .expect("Rust example must have a closing code fence");
                let name = format!("{}-{}", doc.slug, index + 1);
                let source = dir.join(format!("{name}.rs"));
                let executable = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
                let test_executable =
                    dir.join(format!("{name}-test{}", std::env::consts::EXE_SUFFIX));
                fs::write(&source, code).expect("write example");
                for (output, test) in [(&executable, false), (&test_executable, true)] {
                    let mut compiler = Command::new("rustc");
                    compiler
                        .arg("--edition=2024")
                        .arg("--crate-name")
                        .arg(doc.slug.replace('-', "_"));
                    if test {
                        compiler.arg("--test");
                    }
                    let result = compiler
                        .arg(&source)
                        .arg("-o")
                        .arg(output)
                        .output()
                        .expect("run rustc");
                    assert!(
                        result.status.success(),
                        "{} compilation failed: {}",
                        name,
                        String::from_utf8_lossy(&result.stderr)
                    );
                    let result = Command::new(output).output().expect("run compiled example");
                    assert!(
                        result.status.success(),
                        "{} execution failed:\n{}\n{}",
                        name,
                        String::from_utf8_lossy(&result.stdout),
                        String::from_utf8_lossy(&result.stderr)
                    );
                }
            }
        }
        fs::remove_dir_all(dir).expect("remove temporary examples");
    }

    #[test]
    fn sidebar_marks_current_document() {
        let output = sidebar(Some("intro"));
        assert!(output.contains("href=\"/docs/intro\" class=\"active\" aria-current=\"page\""));
    }
}
