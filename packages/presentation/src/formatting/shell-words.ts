// POSIX shell words both ways: quoting the words of a generated command so the shell reads them
// back exactly, and splitting a pasted command line (a "Copy as cURL" line among them) into the
// words bash would pass. Nothing is expanded or run: `$VAR`, `$(…)`, and globs stay literal.

/**
 * A word left bare: only characters no common shell (bash, zsh, POSIX sh) treats specially, so
 * `git reset --soft HEAD~1` reads as people type it. `~` and `=` only after the first character
 * (a leading `~` is tilde expansion, a leading `=` zsh's `=command` expansion), and never `^` (a
 * glob operator under zsh's EXTENDED_GLOB, and a pipe in the historical Bourne shell).
 */
const BARE = /^[A-Za-z0-9_@%+:,./-][A-Za-z0-9_@%+=:,./~-]*$/;

/**
 * One shell word that the shell reads back as exactly `word`: bare when that is safe, otherwise
 * single-quoted (inside which every character is literal) with an embedded `'` written `'\''`.
 */
export function quoteShellWord(word: string): string {
  if (BARE.test(word)) return word;
  return `'${word.replace(/'/g, `'\\''`)}'`;
}

/** A command line whose words the shell splits back into exactly `words`. */
export function shellCommandLine(words: readonly string[]): string {
  return words.map(quoteShellWord).join(' ');
}

/** Why a command line could not be split into words. */
export type ShellWordsErrorCode = 'unclosed-single' | 'unclosed-double' | 'unclosed-ansi';

export type ShellWordsResult =
  | { ok: true; words: string[] }
  | { ok: false; code: ShellWordsErrorCode; offset: number };

const ANSI_ESCAPES: Readonly<Record<string, string>> = {
  a: '\x07',
  b: '\b',
  e: '\x1b',
  E: '\x1b',
  f: '\f',
  n: '\n',
  r: '\r',
  t: '\t',
  v: '\v',
  '\\': '\\',
  "'": "'",
  '"': '"',
  '?': '?',
};

/** Reads one `$'…'` escape at `text[i]` (just after the backslash): its text and the next index. */
function ansiEscape(text: string, i: number): [string, number] {
  const c = text[i];
  if (c in ANSI_ESCAPES) return [ANSI_ESCAPES[c], i + 1];
  const hex = (max: number, from: number) =>
    text.slice(from, from + max).match(/^[0-9a-fA-F]+/)?.[0] ?? '';
  if (c === 'x') {
    const digits = hex(2, i + 1);
    if (digits) return [String.fromCharCode(Number.parseInt(digits, 16)), i + 1 + digits.length];
  }
  if (c === 'u' || c === 'U') {
    const digits = hex(c === 'u' ? 4 : 8, i + 1);
    const codePoint = Number.parseInt(digits, 16);
    if (digits && codePoint <= 0x10ffff)
      return [String.fromCodePoint(codePoint), i + 1 + digits.length];
  }
  const octal = text.slice(i, i + 3).match(/^[0-7]+/)?.[0];
  if (octal) return [String.fromCharCode(Number.parseInt(octal, 8)), i + octal.length];
  return [`\\${c ?? ''}`, i + 1];
}

/**
 * Splits a POSIX shell command line into words the way bash would before running it: blanks
 * separate words; single quotes keep everything literally; double quotes keep everything but
 * `\` before `$`, `` ` ``, `"`, `\`, or a newline; `$'…'` decodes ANSI-C escapes (Chrome's
 * "Copy as cURL (bash)" uses it); a backslash outside quotes escapes the next character and a
 * backslash-newline joins lines. Expansions (`$VAR`, `$(…)`, globs) stay literal text, and a
 * `#` that starts a word begins a comment.
 */
export function splitShellWords(text: string): ShellWordsResult {
  const words: string[] = [];
  let word = '';
  let inWord = false;
  let i = 0;
  const end = () => {
    if (inWord) words.push(word);
    word = '';
    inWord = false;
  };
  while (i < text.length) {
    const c = text[i];
    if (c === ' ' || c === '\t' || c === '\n' || c === '\r') {
      end();
      i += 1;
    } else if (c === '#' && !inWord) {
      while (i < text.length && text[i] !== '\n') i += 1;
    } else if (c === '\\') {
      const next = text[i + 1];
      if (next === '\n') i += 2;
      else if (next === '\r' && text[i + 2] === '\n') i += 3;
      else {
        word += next ?? '';
        inWord = true;
        i += 2;
      }
    } else if (c === "'") {
      const close = text.indexOf("'", i + 1);
      if (close < 0) return { ok: false, code: 'unclosed-single', offset: i };
      word += text.slice(i + 1, close);
      inWord = true;
      i = close + 1;
    } else if (c === '$' && text[i + 1] === "'") {
      const start = i;
      i += 2;
      inWord = true;
      for (;;) {
        if (i >= text.length) return { ok: false, code: 'unclosed-ansi', offset: start };
        const d = text[i];
        if (d === "'") break;
        if (d === '\\') {
          const [decoded, next] = ansiEscape(text, i + 1);
          word += decoded;
          i = next;
        } else {
          word += d;
          i += 1;
        }
      }
      i += 1;
    } else if (c === '"') {
      const start = i;
      i += 1;
      inWord = true;
      for (;;) {
        if (i >= text.length) return { ok: false, code: 'unclosed-double', offset: start };
        const d = text[i];
        if (d === '"') break;
        if (d === '\\' && '$`"\\\n'.includes(text[i + 1] ?? '')) {
          if (text[i + 1] !== '\n') word += text[i + 1];
          i += 2;
        } else {
          word += d;
          i += 1;
        }
      }
      i += 1;
    } else {
      word += c;
      inWord = true;
      i += 1;
    }
  }
  end();
  return { ok: true, words };
}
