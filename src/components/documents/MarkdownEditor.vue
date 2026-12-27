<script setup lang="ts">
import {
  autocompletion,
  closeBrackets,
  closeBracketsKeymap,
  startCompletion,
  type Completion,
  type CompletionContext,
} from '@codemirror/autocomplete';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { markdown } from '@codemirror/lang-markdown';
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { EditorState } from '@codemirror/state';
import { tags } from '@lezer/highlight';
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { EditorView, keymap, placeholder } from '@codemirror/view';
import { PRESET_EMOJIS } from './costants';

export interface MarkdownIssueCompletionItem {
  key: string;
  title: string;
  statusLabel: string;
}

const props = defineProps<{
  modelValue: string;
  label: string;
  placeholder: string;
  issues?: MarkdownIssueCompletionItem[];
}>();

const emit = defineEmits<{
  'update:modelValue': [value: string];
  save: [];
}>();

const host = ref<HTMLDivElement | null>(null);
let view: EditorView | null = null;

const markdownHighlighting = HighlightStyle.define([
  { tag: tags.heading, color: 'var(--markdown-heading)', fontWeight: '700' },
  { tag: tags.strong, fontWeight: '700' },
  { tag: tags.emphasis, fontStyle: 'italic' },
  { tag: tags.strikethrough, textDecoration: 'line-through' },
  { tag: tags.link, color: 'var(--markdown-link)', textDecoration: 'underline' },
  { tag: tags.url, color: 'var(--markdown-url)' },
  {
    tag: tags.monospace,
    color: 'var(--markdown-code)',
    backgroundColor: 'var(--markdown-code-background)',
    fontFamily: 'ui-monospace, SFMono-Regular, Menlo, monospace',
  },
  { tag: tags.quote, color: 'var(--markdown-quote)', fontStyle: 'italic' },
  { tag: tags.processingInstruction, color: 'var(--markdown-syntax)' },
  { tag: tags.meta, color: 'var(--markdown-syntax)' },
]);

function insertText(before: string, after = '', emptySelectionText = '') {
  if (!view) return;

  const { from, to } = view.state.selection.main;
  const rawSelected = view.state.sliceDoc(from, to);

  // Toggle off if already wrapped with identical markers
  if (
    before &&
    after &&
    from >= before.length &&
    view.state.sliceDoc(from - before.length, from) === before &&
    view.state.sliceDoc(to, to + after.length) === after
  ) {
    view.dispatch({
      changes: { from: from - before.length, to: to + after.length, insert: rawSelected },
      selection: { anchor: from - before.length, head: to - before.length },
      userEvent: 'input',
    });
    view.focus();
    return;
  }

  const selectedText = rawSelected || emptySelectionText;
  const insertedText = `${before}${selectedText}${after}`;
  const selectionFrom = from + before.length;
  view.dispatch({
    changes: { from, to, insert: insertedText },
    selection: { anchor: selectionFrom, head: selectionFrom + selectedText.length },
    userEvent: 'input',
  });
  view.focus();
}

function prefixLines(prefix: string) {
  if (!view) return;

  const { from, to } = view.state.selection.main;
  const document = view.state.doc;
  const firstLine = document.lineAt(from);
  const lastPosition = to > from && document.lineAt(to).from === to ? to - 1 : to;
  const lastLine = document.lineAt(lastPosition);
  const selectedText = document.sliceString(firstLine.from, lastLine.to);
  const lines = selectedText.split('\n');

  const isHeadingPrefix = /^#{1,6}\s$/.test(prefix);
  const allHaveSamePrefix = lines.every((line) => line.startsWith(prefix));

  const transformedLines = lines.map((line) => {
    if (allHaveSamePrefix) {
      return line.slice(prefix.length);
    }
    if (isHeadingPrefix) {
      return `${prefix}${line.replace(/^#{1,6}\s+/, '')}`;
    }
    return `${prefix}${line}`;
  });
  const insertedText = transformedLines.join('\n');

  view.dispatch({
    changes: { from: firstLine.from, to: lastLine.to, insert: insertedText },
    selection: { anchor: firstLine.from + insertedText.length },
    userEvent: 'input',
  });
  view.focus();
}

function buildIssueCompletions(query: string): Completion[] {
  const q = query.trim().toLowerCase();
  const list = props.issues || [];
  if (list.length === 0) return [];
  return list
    .filter(
      (item) =>
        !q ||
        item.key.toLowerCase().includes(q) ||
        item.title.toLowerCase().includes(q),
    )
    .slice(0, 10)
    .map((item) => ({
      label: `#${item.key}`,
      detail: `${item.title.slice(0, 30)}${item.title.length > 30 ? '…' : ''} · ${item.statusLabel}`,
      apply: `#${item.key}`,
      type: 'variable',
    }));
}

function markdownCompletions(context: CompletionContext) {
  const emojiMatch = context.matchBefore(/:[\w-]*$/);
  const characterBeforeEmoji = emojiMatch
    ? context.state.sliceDoc(Math.max(0, emojiMatch.from - 1), emojiMatch.from)
    : '';
  if (
    emojiMatch &&
    (emojiMatch.text.length > 1 || context.explicit) &&
    (!characterBeforeEmoji || /\s/.test(characterBeforeEmoji))
  ) {
    return {
      from: emojiMatch.from,
      options: PRESET_EMOJIS.filter((option) =>
        option.label.toLowerCase().includes(emojiMatch.text.toLowerCase()),
      ),
      validFor: /:[\w-]*$/,
    };
  }

  const line = context.state.doc.lineAt(context.pos);
  const textBeforePos = context.state.sliceDoc(line.from, context.pos);

  // Mid-line or typed #Issue reference (e.g. "参考 #", "#TT-5", "#看板")
  const issueMatch = textBeforePos.match(/(^|[\s([{>])#([^\s#`[\]()]*)$/);
  if (issueMatch) {
    const leading = issueMatch[1] || '';
    const issueQuery = issueMatch[2] || '';
    const hashFrom = line.from + (issueMatch.index ?? 0) + leading.length;
    const isAtLineStart = /^\s*$/.test(textBeforePos.slice(0, hashFrom - line.from));

    if (!isAtLineStart || issueQuery.length > 0) {
      const issueOptions = buildIssueCompletions(issueQuery);
      if (issueOptions.length > 0) {
        return {
          from: hashFrom,
          options: issueOptions,
          filter: false,
        };
      }
    }
  }

  const linePrefix = textBeforePos.trimEnd();
  const syntaxTrigger = linePrefix.match(/(#{1,6}|[-*+]|>|`|\*{1,2}|~~|!\[|\[)$/);
  if (syntaxTrigger && /^\s*$/.test(linePrefix.slice(0, -syntaxTrigger[1].length))) {
    const trigger = syntaxTrigger[1];
    const optionsByTrigger: Record<string, Completion[]> = {
      '#': [
        { label: 'Heading 1', detail: '# ', apply: '# ', type: 'keyword' },
        { label: 'Heading 2', detail: '## ', apply: '## ', type: 'keyword' },
        { label: 'Heading 3', detail: '### ', apply: '### ', type: 'keyword' },
        ...buildIssueCompletions('').slice(0, 5),
      ],
      '-': [
        { label: 'Bulleted list', detail: '- ', apply: '- ', type: 'keyword' },
        { label: 'Task list', detail: '- [ ] ', apply: '- [ ] ', type: 'keyword' },
      ],
      '*': [
        { label: 'Bulleted list', detail: '* ', apply: '* ', type: 'keyword' },
        { label: 'Bold text', detail: '**text**', apply: '**bold text**', type: 'text' },
        { label: 'Italic text', detail: '*text*', apply: '*italic text*', type: 'text' },
      ],
      '+': [{ label: 'Bulleted list', detail: '+ ', apply: '+ ', type: 'keyword' }],
      '>': [{ label: 'Block quote', detail: '> ', apply: '> ', type: 'keyword' }],
      '`': [
        { label: 'Inline code', detail: '`code`', apply: '``', type: 'text' },
        { label: 'Code block', detail: '```', apply: '```\n\n```', type: 'keyword' },
      ],
      '~': [{ label: 'Strikethrough', detail: '~~text~~', apply: '~~~~', type: 'text' }],
      '[': [{ label: 'Link', detail: '[text](url)', apply: '[](https://)', type: 'text' }],
      '![': [{ label: 'Image', detail: '![alt](url)', apply: '![]()', type: 'text' }],
    };
    const options = optionsByTrigger[trigger] || optionsByTrigger[trigger.slice(-1)];
    if (options) {
      return {
        from: line.from + linePrefix.length - trigger.length,
        options,
        filter: false,
      };
    }
  }

  if (context.explicit) {
    return {
      from: context.pos,
      options: [
        { label: 'Heading 2', detail: '## ', apply: '## ', type: 'keyword' },
        { label: 'Task list', detail: '- [ ] ', apply: '- [ ] ', type: 'keyword' },
        { label: 'Code block', detail: '```', apply: '```\n\n```', type: 'keyword' },
        { label: 'Bold text', detail: '**text**', apply: '****', type: 'text' },
        { label: 'Link', detail: '[text](url)', apply: '[](https://)', type: 'text' },
        ...buildIssueCompletions('').slice(0, 6),
      ],
      filter: false,
    };
  }

  return null;
}

const editorTheme = EditorView.theme({
  '&': {
    minHeight: '55vh',
    backgroundColor: 'transparent',
    color: 'inherit',
    fontSize: '15px',
  },
  '&.cm-focused': { outline: 'none' },
  '.cm-scroller': { fontFamily: 'inherit', lineHeight: '1.85' },
  '.cm-content': { minHeight: '55vh', padding: '0', caretColor: '#2563eb' },
  '.cm-line': { padding: '0' },
  '.cm-gutters': { display: 'none' },
  '.cm-activeLine': { backgroundColor: 'transparent' },
  '.cm-placeholder': { color: 'var(--markdown-placeholder)' },
  '.cm-tooltip': {
    border: '1px solid var(--markdown-tooltip-border)',
    borderRadius: '0.5rem',
    backgroundColor: 'var(--markdown-tooltip-background)',
    color: 'var(--markdown-tooltip-text)',
    boxShadow: '0 10px 25px rgb(15 23 42 / 0.12)',
  },
  '.cm-tooltip-autocomplete ul': { fontFamily: 'inherit', maxHeight: '16rem' },
  '.cm-tooltip-autocomplete ul li': { padding: '0.35rem 0.6rem' },
  '.cm-tooltip-autocomplete ul li[aria-selected]': {
    backgroundColor: 'var(--markdown-tooltip-selected)',
    color: 'var(--markdown-tooltip-text)',
  },
});

onMounted(() => {
  if (!host.value) return;

  view = new EditorView({
    parent: host.value,
    state: EditorState.create({
      doc: props.modelValue,
      extensions: [
        markdown(),
        syntaxHighlighting(markdownHighlighting),
        history(),
        closeBrackets(),
        autocompletion({
          override: [markdownCompletions],
          activateOnTyping: true,
          maxRenderedOptions: 12,
        }),
        keymap.of([
          { key: 'Mod-b', run: () => { insertText('**', '**', 'bold text'); return true; } },
          { key: 'Mod-i', run: () => { insertText('*', '*', 'italic text'); return true; } },
          { key: 'Mod-k', run: () => { insertText('[', '](https://)', 'link'); return true; } },
          { key: 'Mod-s', run: () => { emit('save'); return true; } },
          { key: 'Ctrl-Space', run: startCompletion },
          { key: 'Cmd-Space', run: startCompletion },
          indentWithTab,
          ...closeBracketsKeymap,
          ...defaultKeymap,
          ...historyKeymap,
        ]),
        EditorView.lineWrapping,
        placeholder(props.placeholder),
        EditorView.contentAttributes.of({
          'aria-label': props.label,
          spellcheck: 'true',
        }),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) emit('update:modelValue', update.state.doc.toString());
        }),
        editorTheme,
      ],
    }),
  });
});

watch(
  () => props.modelValue,
  (value) => {
    if (!view || view.state.doc.toString() === value) return;
    view.dispatch({
      changes: { from: 0, to: view.state.doc.length, insert: value },
    });
  },
);

onBeforeUnmount(() => {
  view?.destroy();
  view = null;
});

defineExpose({
  insertText,
  prefixLines,
  focus: () => view?.focus(),
});
</script>

<template>
  <div ref="host" class="markdown-editor" />
</template>
