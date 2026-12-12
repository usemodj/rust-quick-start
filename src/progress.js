(() => {
    const key = 'rust-study-progress';

    function load() {
        try {
            const value = JSON.parse(localStorage.getItem(key) || '[]');
            return new Set(Array.isArray(value) ? value.filter((item) => typeof item === 'string') : []);
        } catch (_) {
            return new Set();
        }
    }

    function save(done) {
        try {
            localStorage.setItem(key, JSON.stringify([...done]));
        } catch (_) {
            // Progress is a convenience; reading still works without storage.
        }
    }

    function markCards(done) {
        const cards = document.querySelectorAll('.card[data-slug]');
        cards.forEach((card) => card.classList.toggle('is-done', done.has(card.dataset.slug)));
        document.querySelectorAll('.part-group').forEach((group) => {
            const groupCards = group.querySelectorAll('.card[data-slug]');
            const count = [...groupCards].filter((card) => done.has(card.dataset.slug)).length;
            const label = group.querySelector('.part-progress');
            if (label) label.textContent = `${count} / ${groupCards.length} 완료`;
            const bar = group.querySelector('.part-bar > span');
            if (bar) bar.style.width = `${groupCards.length ? (count * 100) / groupCards.length : 0}%`;
        });
        const summary = document.getElementById('progress-summary');
        if (summary && cards.length) {
            const count = [...cards].filter((card) => done.has(card.dataset.slug)).length;
            summary.textContent = `전체 진행도 ${count} / ${cards.length}`;
        }
    }

    const done = load();
    markCards(done);

    const match = /^\/docs\/([^/]+)\/?$/.exec(location.pathname);
    if (!match) return;
    const slug = decodeURIComponent(match[1]);
    const links = [...document.querySelectorAll('.sidebar a[href^="/docs/"]')];
    const refresh = () => {
        links.forEach((link) => {
            link.classList.toggle('is-done', done.has(decodeURIComponent(link.getAttribute('href').slice(6))));
        });
        button.setAttribute('aria-pressed', String(done.has(slug)));
        button.textContent = done.has(slug) ? '✓ 읽음 (다시 누르면 취소)' : '읽음으로 표시';
    };

    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'mark-read';
    button.addEventListener('click', () => {
        if (done.has(slug)) done.delete(slug);
        else done.add(slug);
        save(done);
        refresh();
    });
    const nav = document.querySelector('.doc-nav');
    if (nav) nav.before(button);
    refresh();
})();
