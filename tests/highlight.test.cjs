const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const source = fs.readFileSync(path.join(__dirname, '..', 'src', 'highlight.js'), 'utf8');
const sandbox = { module: { exports: {} } };
vm.runInNewContext(source, sandbox);
const { highlightRust } = sandbox.module.exports;

function plain(html) {
    return html.replace(/<[^>]+>/g, '').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&amp;/g, '&');
}

test('highlights keywords, types, macros, strings, comments and lifetimes', () => {
    const code = 'fn main() { let s: &\'a String = "hi"; println!("{}", 1u8); } // done';
    const html = highlightRust(code);
    assert.match(html, /<span class="tok-keyword">fn<\/span>/);
    assert.match(html, /<span class="tok-function">main<\/span>/);
    assert.match(html, /<span class="tok-lifetime">'a<\/span>/);
    assert.match(html, /<span class="tok-type">String<\/span>/);
    assert.match(html, /<span class="tok-macro">println!<\/span>/);
    assert.match(html, /<span class="tok-string">&quot;hi&quot;<\/span>/);
    assert.match(html, /<span class="tok-number">1u8<\/span>/);
    assert.match(html, /<span class="tok-comment">\/\/ done<\/span>/);
});

test('escapes HTML and preserves the original text', () => {
    const code = 'let v: Vec<u8> = vec![]; // <script>alert(1)</script>\nlet c = \'x\'; /* a & b */';
    const html = highlightRust(code);
    assert.ok(!html.includes('<script>'));
    assert.equal(plain(html), code);
});