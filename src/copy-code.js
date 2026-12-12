(() => {
    document.querySelectorAll('.markdown pre > code').forEach((code) => {
        const pre = code.parentElement;
        const wrapper = document.createElement('div');
        const toolbar = document.createElement('div');
        const status = document.createElement('span');
        const button = document.createElement('button');

        wrapper.className = 'code-block';
        toolbar.className = 'code-block-toolbar';
        status.className = 'code-copy-status';
        status.setAttribute('role', 'status');
        button.className = 'code-copy-button';
        button.type = 'button';
        button.textContent = '코드 복사';

        pre.before(wrapper);
        wrapper.append(toolbar, pre);
        toolbar.append(status, button);

        let resetTimer;
        button.addEventListener('click', async () => {
            clearTimeout(resetTimer);
            button.disabled = true;
            button.textContent = '코드 복사';
            status.textContent = '';
            try {
                if (!navigator.clipboard || !navigator.clipboard.writeText) {
                    throw new Error('클립보드 API를 사용할 수 없습니다.');
                }
                await navigator.clipboard.writeText(code.textContent);
                button.textContent = '복사됨';
                status.textContent = '코드를 복사했습니다.';
                resetTimer = setTimeout(() => {
                    button.textContent = '코드 복사';
                    status.textContent = '';
                }, 3000);
            } catch (error) {
                console.error('코드 복사 실패:', error);
                const selection = window.getSelection();
                if (selection) {
                    const range = document.createRange();
                    range.selectNodeContents(code);
                    selection.removeAllRanges();
                    selection.addRange(range);
                    status.textContent = '복사하지 못했습니다. 선택된 코드를 직접 복사하세요.';
                } else {
                    status.textContent = '복사하지 못했습니다. 코드를 직접 선택해 복사하세요.';
                }
            } finally {
                button.disabled = false;
            }
        });
    });
})();
