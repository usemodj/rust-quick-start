(() => {
    const article = document.querySelector('.article');
    const layout = document.querySelector('.doc-layout');
    if (!article || !layout) return;

    // Table of contents built from the h2/h3 headings that the server gives ids to.
    const headings = [...article.querySelectorAll('.markdown h2[id], .markdown h3[id]')];
    if (headings.length > 1) {
        const build = (tag, className) => {
            const nav = document.createElement(tag);
            nav.className = className;
            return nav;
        };
        const makeList = () => {
            const list = document.createElement('ol');
            headings.forEach((heading) => {
                const item = document.createElement('li');
                const link = document.createElement('a');
                item.className = heading.tagName === 'H3' ? 'toc-sub' : 'toc-main';
                link.href = `#${heading.id}`;
                link.textContent = heading.textContent;
                item.append(link);
                list.append(item);
            });
            return list;
        };

        const aside = build('nav', 'toc');
        aside.setAttribute('aria-label', '이 페이지의 목차');
        const title = document.createElement('p');
        title.className = 'toc-title';
        title.textContent = '이 페이지';
        aside.append(title, makeList());
        layout.append(aside);

        const inline = build('details', 'toc-inline');
        const summary = document.createElement('summary');
        summary.textContent = '이 페이지의 목차';
        inline.append(summary, makeList());
        const markdown = article.querySelector('.markdown');
        if (markdown) markdown.before(inline);

        const links = [...document.querySelectorAll('.toc a')];
        const setActive = (id) => {
            links.forEach((link) => {
                const active = link.getAttribute('href') === `#${id}`;
                link.classList.toggle('active', active);
                if (active) link.setAttribute('aria-current', 'location');
                else link.removeAttribute('aria-current');
            });
        };
        const onScroll = () => {
            let current = headings[0].id;
            for (const heading of headings) {
                if (heading.getBoundingClientRect().top <= 120) current = heading.id;
            }
            setActive(current);
        };
        let ticking = false;
        window.addEventListener('scroll', () => {
            if (ticking) return;
            ticking = true;
            requestAnimationFrame(() => {
                ticking = false;
                onScroll();
            });
        }, { passive: true });
        onScroll();
    }

    // "Run" buttons open complete Rust examples in the official Playground.
    const PLAYGROUND = 'https://play.rust-lang.org/';
    document.querySelectorAll('.markdown pre > code.language-rust').forEach((code) => {
        const toolbar = code.closest('.code-block')?.querySelector('.code-block-toolbar');
        if (!toolbar) return;
        const run = document.createElement('button');
        run.type = 'button';
        run.className = 'code-run-button';
        run.textContent = '▶ Playground';
        run.addEventListener('click', async () => {
            const source = code.textContent;
            const url = `${PLAYGROUND}?version=stable&mode=debug&edition=2024&code=${encodeURIComponent(source)}`;
            // The Playground CDN rejects URLs over ~8 KB with "414 ERROR"; longer examples go through the clipboard.
            if (url.length <= 7500) {
                window.open(url, '_blank', 'noopener');
                return;
            }
            let copied = false;
            try {
                await navigator.clipboard.writeText(source);
                copied = true;
            } catch (_) {
                // The user can still select and copy the code manually.
            }
            const original = run.textContent;
            run.textContent = copied ? '코드 복사됨 · Playground에 붙여넣기' : '코드를 직접 복사해 붙여넣으세요';
            setTimeout(() => { run.textContent = original; }, 4000);
            window.open(PLAYGROUND, '_blank', 'noopener');
        });
        toolbar.append(run);
    });
})();
