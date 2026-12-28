import { marked } from 'marked';
import type { Issue, IssueStatus, ProjectDocument } from '@/types/domain';

export interface DocumentTocItem {
  id: string;
  text: string;
  level: 1 | 2 | 3;
}

export interface RenderedProjectDocument {
  html: string;
  toc: DocumentTocItem[];
  referencedIssues: Issue[];
}

export interface DocumentSummaryMeta {
  signature: string;
  preview: string;
  searchText: string;
  unitCount: number;
  readingMinutes: number;
  mentionedKeys: string[];
}

interface RenderDocumentOptions {
  issueByKey: Map<string, Issue>;
  statusLabel: (status: IssueStatus) => string;
  isDoneStatus: (status: IssueStatus) => boolean;
  copyCodeLabel: string;
}

const LEGACY_HTML_PATTERN =
  /^\s*<(?:a|b|blockquote|br|code|del|div|em|h[1-6]|hr|i|li|ol|p|pre|s|strong|table|ul|img)\b/i;

const ALLOWED_DOC_TAGS = new Set([
  'a',
  'b',
  'blockquote',
  'br',
  'code',
  'del',
  'div',
  'em',
  'h1',
  'h2',
  'h3',
  'h4',
  'h5',
  'h6',
  'hr',
  'i',
  'li',
  'ol',
  'p',
  'pre',
  's',
  'strong',
  'table',
  'tbody',
  'td',
  'th',
  'thead',
  'tr',
  'u',
  'ul',
]);

const SAFE_IMAGE_SRC_PATTERN =
  /^(?:data:image\/(?:png|jpeg|gif|webp);base64,[a-z0-9+/]+=*|https?:\/\/[^\s"'<>]+)$/i;

const ISSUE_KEY_TOKEN_REGEX = /(^|[^A-Za-z0-9_/-])#?([A-Z][A-Z0-9]{1,9}-\d+)\b/g;

const summaryCache = new Map<string, DocumentSummaryMeta>();

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function safeHref(value: string): { href: string; external: boolean } | null {
  const trimmed = value.trim();
  if (!trimmed) return null;
  if (trimmed.startsWith('#')) {
    return { href: trimmed, external: false };
  }
  if (/^(https?:|mailto:)/i.test(trimmed)) {
    return { href: trimmed, external: /^https?:/i.test(trimmed) };
  }
  return null;
}

function slugifyHeading(text: string, index: number, usedIds: Set<string>): string {
  const base = text
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s-]/gu, '')
    .replace(/\s+/g, '-')
    .slice(0, 48);
  const root = `doc-sec-${base || index}`;
  let candidate = root;
  let suffix = 2;
  while (usedIds.has(candidate)) {
    candidate = `${root}-${suffix}`;
    suffix += 1;
  }
  usedIds.add(candidate);
  return candidate;
}

export function stripMarkdownFast(raw: string): string {
  if (!raw) return '';
  return raw
    // Strip embedded base64 data URLs before further regex work
    .replace(/data:image\/[a-z0-9.+-]+;base64,[A-Za-z0-9+/=]+/gi, '')
    // Strip code fence markers while keeping code content searchable
    .replace(/```[\w-]*\n?/g, ' ')
    // Images ![alt](url) -> alt
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1 ')
    // Links [text](url) -> text
    .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
    // HTML tags
    .replace(/<[^>]+>/g, ' ')
    // Markdown headings / blockquotes / task boxes / list markers
    .replace(/^\s*(?:#{1,6}\s+|>\s+|[-*+]\s+\[[ xX]\]\s+|[-*+]\s+|\d+\.\s+)/gm, '')
    // Inline emphasis & code markers
    .replace(/(\*\*|__|~~|`)/g, '')
    .replace(/\s+/g, ' ')
    .trim();
}

export function countReadableUnits(plainText: string): number {
  if (!plainText) return 0;
  const cjkMatches = plainText.match(/[\u4e00-\u9fff\u3400-\u4dbf]/g);
  const cjkCount = cjkMatches ? cjkMatches.length : 0;
  const nonCjkWords = plainText
    .replace(/[\u4e00-\u9fff\u3400-\u4dbf]/g, ' ')
    .trim()
    .split(/\s+/)
    .filter(Boolean).length;
  return cjkCount + nonCjkWords;
}

export function extractMentionedIssueKeys(raw: string): string[] {
  if (!raw) return [];
  const stripped = raw.replace(/data:image\/[a-z0-9.+-]+;base64,[A-Za-z0-9+/=]+/gi, '');
  const keys = new Set<string>();
  let match: RegExpExecArray | null;
  const regex = /(^|[^A-Za-z0-9_/-])#?([A-Z][A-Z0-9]{1,9}-\d+)\b/g;
  while ((match = regex.exec(stripped)) !== null) {
    keys.add(match[2]);
  }
  return Array.from(keys);
}

export function getDocumentSummaryMeta(doc: Pick<ProjectDocument, 'id' | 'title' | 'content' | 'updatedAt'>): DocumentSummaryMeta {
  const signature = `${doc.updatedAt}:${doc.title}:${doc.content.length}:${doc.content.slice(0, 48)}`;
  const cached = summaryCache.get(doc.id);
  if (cached && cached.signature === signature) {
    return cached;
  }

  const plainBody = stripMarkdownFast(doc.content);
  const unitCount = countReadableUnits(`${doc.title} ${plainBody}`);
  const readingMinutes = Math.max(1, Math.ceil(unitCount / 320));
  const meta: DocumentSummaryMeta = {
    signature,
    preview: plainBody.slice(0, 140),
    searchText: `${doc.title}\n${plainBody}`.toLocaleLowerCase(),
    unitCount,
    readingMinutes,
    mentionedKeys: extractMentionedIssueKeys(`${doc.title}\n${doc.content}`),
  };
  summaryCache.set(doc.id, meta);
  return meta;
}

export function buildSearchSnippet(content: string, rawQuery: string, radius = 34): string | null {
  const query = rawQuery.trim().toLocaleLowerCase();
  if (!query) return null;
  const plain = stripMarkdownFast(content);
  const index = plain.toLocaleLowerCase().indexOf(query);
  if (index < 0) return null;
  const start = Math.max(0, index - radius);
  const end = Math.min(plain.length, index + query.length + radius);
  const prefix = start > 0 ? '…' : '';
  const suffix = end < plain.length ? '…' : '';
  return `${prefix}${plain.slice(start, end)}${suffix}`;
}

function renderIssuePillHtml(
  issue: Issue,
  options: RenderDocumentOptions,
): string {
  const done = options.isDoneStatus(issue.status);
  const statusText = options.statusLabel(issue.status);
  const titleAttr = `${issue.key} · ${issue.title} (${statusText})`;
  return (
    `<button type="button" class="doc-issue-pill${done ? ' is-done' : ''}" ` +
    `data-issue-id="${escapeHtml(issue.id)}" data-issue-type="${escapeHtml(issue.issueType)}" ` +
    `title="${escapeHtml(titleAttr)}">` +
    `<span class="doc-issue-pill-dot" aria-hidden="true"></span>` +
    `<span class="doc-issue-pill-key">${escapeHtml(issue.key)}</span>` +
    `<span class="doc-issue-pill-title">${escapeHtml(issue.title)}</span>` +
    `<span class="doc-issue-pill-status">${escapeHtml(statusText)}</span>` +
    `</button>`
  );
}

function renderTextWithIssueMentions(
  rawText: string,
  options: RenderDocumentOptions,
  referencedMap: Map<string, Issue>,
  allowIssueMentions: boolean,
): string {
  if (!allowIssueMentions || options.issueByKey.size === 0) {
    return escapeHtml(rawText);
  }

  let cursor = 0;
  let result = '';
  ISSUE_KEY_TOKEN_REGEX.lastIndex = 0;
  let match: RegExpExecArray | null;

  while ((match = ISSUE_KEY_TOKEN_REGEX.exec(rawText)) !== null) {
    const leading = match[1] || '';
    const key = match[2];
    const issue = options.issueByKey.get(key);
    const tokenStart = match.index + leading.length;

    if (!issue) {
      continue;
    }

    result += escapeHtml(rawText.slice(cursor, tokenStart));
    referencedMap.set(issue.id, issue);
    result += renderIssuePillHtml(issue, options);
    cursor = match.index + match[0].length;
  }

  if (cursor === 0) {
    return escapeHtml(rawText);
  }
  result += escapeHtml(rawText.slice(cursor));
  return result;
}

export function renderProjectDocument(
  value: string,
  options: RenderDocumentOptions,
): RenderedProjectDocument {
  if (!value || !value.trim()) {
    return { html: '', toc: [], referencedIssues: [] };
  }

  const rawHtml = LEGACY_HTML_PATTERN.test(value)
    ? value
    : marked.parse(value, { async: false, gfm: true });

  const parsed = new DOMParser().parseFromString(rawHtml, 'text/html');
  const toc: DocumentTocItem[] = [];
  const referencedMap = new Map<string, Issue>();
  const usedHeadingIds = new Set<string>();
  let headingCounter = 0;

  const cleanNode = (node: Node, insideCodeOrLink: boolean): string => {
    if (node.nodeType === 3) {
      return renderTextWithIssueMentions(
        node.nodeValue || '',
        options,
        referencedMap,
        !insideCodeOrLink,
      );
    }
    if (node.nodeType !== 1) return '';

    const element = node as HTMLElement;
    const tag = element.tagName.toLowerCase();

    if (tag === 'img') {
      const src = (element.getAttribute('src') || '').trim();
      if (!SAFE_IMAGE_SRC_PATTERN.test(src)) return '';
      const alt = (element.getAttribute('alt') || '').slice(0, 500);
      return `<img src="${escapeHtml(src)}" alt="${escapeHtml(alt)}" loading="lazy" class="doc-zoomable-image">`;
    }

    if (tag === 'input') {
      // Only rendered inside <li> task-list handling below
      return '';
    }

    if (tag === 'pre') {
      const codeEl = element.querySelector('code');
      const rawCode = codeEl ? codeEl.textContent || '' : element.textContent || '';
      const langClass = codeEl?.getAttribute('class') || '';
      const langMatch = langClass.match(/language-([\w+#.-]+)/i);
      const langLabel = langMatch ? langMatch[1].toLowerCase() : 'code';
      return (
        `<div class="doc-code-block">` +
        `<div class="doc-code-header">` +
        `<span class="doc-code-lang">${escapeHtml(langLabel)}</span>` +
        `<button type="button" class="doc-copy-code-btn" data-copy-code="true">${escapeHtml(options.copyCodeLabel)}</button>` +
        `</div>` +
        `<pre><code>${escapeHtml(rawCode)}</code></pre>` +
        `</div>`
      );
    }

    if (tag === 'li') {
      const firstElement = Array.from(element.childNodes).find(
        (child) => !(child.nodeType === 3 && !(child.nodeValue || '').trim()),
      );
      if (
        firstElement &&
        firstElement.nodeType === 1 &&
        (firstElement as HTMLElement).tagName.toLowerCase() === 'input' &&
        ((firstElement as HTMLElement).getAttribute('type') || '').toLowerCase() === 'checkbox'
      ) {
        const checked = (firstElement as HTMLInputElement).checked || (firstElement as HTMLElement).hasAttribute('checked');
        const childrenHtml = Array.from(element.childNodes)
          .filter((child) => child !== firstElement)
          .map((child) => cleanNode(child, insideCodeOrLink))
          .join('')
          .trim();
        const checkSvg = checked
          ? '<svg viewBox="0 0 16 16" fill="none" aria-hidden="true"><path d="M3.5 8.5L6.5 11.5L12.5 4.5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>'
          : '';
        return (
          `<li class="doc-task-item${checked ? ' is-checked' : ''}">` +
          `<span class="doc-task-box${checked ? ' is-checked' : ''}" role="checkbox" aria-checked="${checked}" aria-label="Task item">${checkSvg}</span>` +
          `<div class="doc-task-body">${childrenHtml}</div>` +
          `</li>`
        );
      }
    }

    const nextInsideCodeOrLink = insideCodeOrLink || tag === 'code' || tag === 'a';
    const children = Array.from(element.childNodes)
      .map((child) => cleanNode(child, nextInsideCodeOrLink))
      .join('');

    if (!ALLOWED_DOC_TAGS.has(tag)) return children;
    if (tag === 'br' || tag === 'hr') return `<${tag}>`;

    if (tag === 'a') {
      const rawHref = (element.getAttribute('href') || '').trim();
      const issueHrefMatch = rawHref.match(/^issue:([A-Z][A-Z0-9]{1,9}-\d+)$/i);
      if (issueHrefMatch) {
        const issue = options.issueByKey.get(issueHrefMatch[1].toUpperCase());
        if (issue) {
          referencedMap.set(issue.id, issue);
          return renderIssuePillHtml(issue, options);
        }
      }
      const safe = safeHref(rawHref);
      if (!safe) return children;
      const targetAttrs = safe.external ? ' target="_blank" rel="noopener noreferrer"' : '';
      return `<a href="${escapeHtml(safe.href)}"${targetAttrs} title="${escapeHtml(safe.href)}">${children}</a>`;
    }

    if (tag === 'h1' || tag === 'h2' || tag === 'h3' || tag === 'h4' || tag === 'h5' || tag === 'h6') {
      headingCounter += 1;
      const plainHeading = (element.textContent || '').replace(/\s+/g, ' ').trim();
      const id = slugifyHeading(plainHeading, headingCounter, usedHeadingIds);
      const level = Number(tag.slice(1));
      if (plainHeading && (level === 1 || level === 2 || level === 3)) {
        toc.push({ id, text: plainHeading, level });
      }
      return `<${tag} id="${escapeHtml(id)}">${children}</${tag}>`;
    }

    if (tag === 'table') {
      return `<div class="doc-table-scroll"><table>${children}</table></div>`;
    }

    return `<${tag}>${children}</${tag}>`;
  };

  const html = Array.from(parsed.body.childNodes)
    .map((node) => cleanNode(node, false))
    .join('');

  const textOnly = html.replace(/<[^>]*>/g, '').replace(/&nbsp;/g, ' ').trim();
  if (!textOnly && !/<img\b/i.test(html)) {
    return { html: '', toc: [], referencedIssues: [] };
  }

  return {
    html,
    toc,
    referencedIssues: Array.from(referencedMap.values()),
  };
}
