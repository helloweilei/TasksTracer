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

const props = defineProps<{
  modelValue: string;
  label: string;
  placeholder: string;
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
  const selectedText = view.state.sliceDoc(from, to) || emptySelectionText;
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
  const insertedText = lines.map((line) => `${prefix}${line}`).join('\n');
  const selectionFrom = from + prefix.length;
  const selectionTo = to + prefix.length * lines.length;

  view.dispatch({
    changes: { from: firstLine.from, to: lastLine.to, insert: insertedText },
    selection: { anchor: selectionFrom, head: selectionTo },
    userEvent: 'input',
  });
  view.focus();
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
  const linePrefix = context.state.sliceDoc(line.from, context.pos).trimEnd();
  const syntaxTrigger = linePrefix.match(/(#{1,6}|[-*+]|>|`|\*{1,2}|~~|!\[|\[)$/);
  if (syntaxTrigger && /^\s*$/.test(linePrefix.slice(0, -syntaxTrigger[1].length))) {
    const trigger = syntaxTrigger[1];
    const optionsByTrigger: Record<string, Completion[]> = {
      '#': [
        { label: 'Heading 1', detail: '# ', apply: '# ', type: 'keyword' },
        { label: 'Heading 2', detail: '## ', apply: '## ', type: 'keyword' },
        { label: 'Heading 3', detail: '### ', apply: '### ', type: 'keyword' },
      ],
      '-': [{ label: 'Bulleted list', detail: '- ', apply: '- ', type: 'keyword' }],
      '*': [
        { label: 'Bulleted list', detail: '* ', apply: '* ', type: 'keyword' },
        { label: 'Bold text', detail: '**text**', apply: '**bold text**', type: 'text' },
        { label: 'Italic text', detail: '*text*', apply: '*italic text*', type: 'text' },
      ],
      '+': [{ label: 'Bulleted list', detail: '+ ', apply: '+ ', type: 'keyword' }],
      '>': [{ label: 'Block quote', detail: '> ', apply: '> ', type: 'keyword' }],
      '`': [{ label: 'Inline code', detail: '`code`', apply: '``', type: 'text' }],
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
        { label: 'Heading 1', detail: '# ', apply: '# ', type: 'keyword' },
        { label: 'Bold text', detail: '**text**', apply: '****', type: 'text' },
        { label: 'Bulleted list', detail: '- ', apply: '- ', type: 'keyword' },
        { label: 'Link', detail: '[text](url)', apply: '[](https://)', type: 'text' },
      ],
    };
  }

  return null;
}

const editorTheme = EditorView.theme({
  '&': {
    minHeight: '55vh',
    backgroundColor: 'transparent',
    color: 'inherit',
    fontSize: '16px',
  },
  '&.cm-focused': { outline: 'none' },
  '.cm-scroller': { fontFamily: 'inherit', lineHeight: '2' },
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
