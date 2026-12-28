<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import {
  Bold,
  ImagePlus,
  Italic,
  Link,
  List,
  ListOrdered,
  Quote,
  Smile,
  Underline,
} from 'lucide-vue-next';
import { usePreferencesStore } from '@/stores/preferences';
import { sanitizeRichText } from '@/utils/richText';
import { openExternalLink } from '@/utils/openExternalLink';

const props = withDefaults(
  defineProps<{
    modelValue: string;
    label: string;
    placeholder: string;
    readonly?: boolean;
  }>(),
  { readonly: false },
);

const emit = defineEmits<{
  'update:modelValue': [value: string];
  blur: [];
}>();

const prefs = usePreferencesStore();
const editorRef = ref<HTMLDivElement | null>(null);
const imageInputRef = ref<HTMLInputElement | null>(null);
const focused = ref(false);
const emojiOpen = ref(false);
const emojiQuery = ref('');
const activeEmojiGroup = ref('smileys');
const linkOpen = ref(false);
const linkUrl = ref('');
const errorMessage = ref('');

const MAX_SOURCE_IMAGE_BYTES = 8 * 1024 * 1024;
const MAX_EMBEDDED_IMAGE_BYTES = 1024 * 1024;
const MAX_IMAGE_DIMENSION = 1600;
const SUPPORTED_IMAGE_TYPES = new Set(['image/png', 'image/jpeg', 'image/webp', 'image/gif']);

interface EmojiEntry {
  character: string;
  keywords: string;
}

interface EmojiGroup {
  id: string;
  label: string;
  emojis: EmojiEntry[];
}

function parseEmojiList(value: string): EmojiEntry[] {
  return value.split(' ').map((entry) => {
    const [character, keywords] = entry.split(':');
    return { character, keywords };
  });
}

const emojiGroups = computed<EmojiGroup[]>(() => [
  {
    id: 'smileys',
    label: prefs.t.issue.emojiSmileys,
    emojis: parseEmojiList(
      '😀:grin 😃:smile 😄:happy 😁:beaming 😆:laugh 😅:sweat-smile 😂:joy 🙂:slightly-smiling 🙃:upside-down 🫠:melting 😉:wink 😊:blush 😇:halo 🥰:love-smile 😍:heart-eyes 🤩:star-eyes 😘:kiss 😗:kissing 😚:closed-eyes-kiss 😋:yum 😛:tongue 😜:wink-tongue 🤪:zany 😝:squint-tongue 🤑:money-mouth 🤗:hug 🤭:hand-over-mouth 🫢:open-eyes 🫣:peeking 🤫:shush 🤔:thinking 🫡:salute 🤐:zipper-mouth 🤨:raised-eyebrow 😐:neutral 😑:expressionless 😶:no-mouth 🫥:dotted-line 😏:smirk 😒:unamused 🙄:rolling-eyes 😬:grimace 😮‍💨:exhale 🤥:lying 🫨:shaking 😌:relieved 😔:pensive 😪:sleepy 🤤:drooling 😴:sleeping 😷:mask 🤒:thermometer 🤕:bandage 🤢:nauseated 🤮:vomit 🤧:sneeze 🥵:hot 🥶:cold 🥴:woozy 😵:dizzy 🤯:exploding-head 🥳:party 🥸:disguise 😎:cool 🤓:nerd 🧐:monocle 😕:confused 🫤:diagonal-mouth 😟:worried 🙁:frown ☹️:sad 😮:surprised 😯:hushed 😲:astonished 😳:flushed 🥺:pleading 😦:frowning-open 😧:anguished 😨:fearful 😰:anxious 😥:sad-relieved 😢:cry 😭:sobbing 😱:scream 😖:confounded 😣:persevere 😞:disappointed 😓:downcast-sweat 😩:weary 😫:tired 🥱:yawning 😤:triumph 😡:rage 😠:angry 🤬:swearing 😈:smiling-devil 👿:angry-devil 💀:skull ☠️:crossbones 💩:poop 🤡:clown 👻:ghost 👽:alien 🤖:robot 👾:space-invader'
    ),
  },
  {
    id: 'people',
    label: prefs.t.issue.emojiPeople,
    emojis: parseEmojiList(
      '👋:wave 🤚:raised-back-hand 🖐️:hand 👌:ok 👏:clap 🙌:raised-hands 👐:open-hands 🤲:palms-up 🤝:handshake 🙏:pray ✍️:writing 💅:nail-polish 🤳:selfie 💪:flex 💍:ring 💄:lipstick 💋:kiss-mark 👶:baby 🧒:child 👦:boy 👧:girl 🧑:person 👨:man 👩:woman 🧓:older-person 👴:old-man 👵:old-woman 🧔:bearded-person 👮:police 👷:construction 🧑‍⚕️:health-worker 🧑‍🎓:student 🧑‍🏫:teacher 🧑‍💻:technologist 🧑‍🔧:mechanic 🧑‍🍳:cook 🧑‍🚀:astronaut 🧑‍🎨:artist 🧑‍🚒:firefighter 🕵️:detective 👰:bride 🤵:tuxedo-person 🧘:meditation 🏃:running 🚶:walking 🧍:standing 🧎:kneeling 🧑‍🦽:wheelchair 🧑‍🦯:white-cane 💃:dancing 🕺:man-dancing 🕴️:levitating 🧑‍🤝‍🧑:people-holding-hands 👭:women-holding-hands 👬:men-holding-hands 🫂:people-hugging 👪:family 🗣️:speaking-head 👤:silhouette 👥:silhouettes'
    ),
  },
  {
    id: 'nature',
    label: prefs.t.issue.emojiNature,
    emojis: parseEmojiList(
      '🐶:dog 🐱:cat 🐭:mouse 🐹:hamster 🐰:rabbit 🦊:fox 🐻:bear 🐼:panda 🐨:koala 🐯:tiger 🦁:lion 🐮:cow 🐷:pig 🐸:frog 🐵:monkey 🙈:see-no-evil 🙉:hear-no-evil 🙊:speak-no-evil 🐔:chicken 🐧:penguin 🐦:bird 🐤:baby-chick 🦆:duck 🦉:owl 🦇:bat 🐺:wolf 🐗:boar 🐴:horse 🦄:unicorn 🐝:bee 🦋:butterfly 🐌:snail 🐞:ladybug 🐜:ant 🪲:beetle 🕷️:spider 🦂:scorpion 🐢:turtle 🐍:snake 🦎:lizard 🐙:octopus 🦑:squid 🦀:crab 🐠:tropical-fish 🐬:dolphin 🐳:whale 🦈:shark 🐊:crocodile 🐅:tiger 🐆:leopard 🦓:zebra 🦒:giraffe 🐘:elephant 🦏:rhinoceros 🦛:hippopotamus 🐪:camel 🦘:kangaroo 🦬:bison 🦣:mammoth 🐿️:chipmunk 🦔:hedgehog 🐾:paw-prints 🌵:cactus 🎄:evergreen 🌲:tree 🌳:deciduous 🌴:palm-tree 🌱:seedling 🌿:herb ☘️:shamrock 🍀:four-leaf-clover 🍁:maple-leaf 🍂:fallen-leaf 🍃:leaves 🌷:tulip 🌹:rose 🌻:sunflower 🌼:blossom 🌸:cherry-blossom 💐:bouquet 🌾:sheaf-of-rice 🌍:earth 🌙:moon ⭐:star ☀️:sun 🌤️:sun-behind-cloud 🌧️:rain-cloud ⛈️:thunderstorm 🌈:rainbow ❄️:snowflake 🔥:fire 💧:droplet 🌊:wave'
    ),
  },
  {
    id: 'food',
    label: prefs.t.issue.emojiFood,
    emojis: parseEmojiList(
      '🍏:green-apple 🍎:red-apple 🍐:pear 🍊:orange 🍋:lemon 🍌:banana 🍉:watermelon 🍇:grapes 🍓:strawberry 🫐:blueberries 🍈:melon 🍒:cherries 🍑:peach 🥭:mango 🍍:pineapple 🥥:coconut 🥝:kiwi 🍅:tomato 🥑:avocado 🍆:eggplant 🥔:potato 🥕:carrot 🌽:corn 🌶️:pepper 🫑:bell-pepper 🥒:cucumber 🥬:leafy-green 🥦:broccoli 🧄:garlic 🧅:onion 🍄:mushroom 🥜:peanuts 🌰:chestnut 🍞:bread 🥐:croissant 🥖:baguette 🥨:pretzel 🧀:cheese 🥚:egg 🍳:cooking 🧈:butter 🥞:pancakes 🧇:waffle 🥓:bacon 🍗:poultry-leg 🍖:meat 🍔:burger 🍟:fries 🍕:pizza 🌭:hot-dog 🥪:sandwich 🌮:taco 🌯:burrito 🫔:tamale 🥗:salad 🥘:shallow-pan 🍝:spaghetti 🍜:noodles 🍲:pot-of-food 🍛:curry 🍣:sushi 🍱:bento 🥟:dumpling 🍤:fried-shrimp 🍙:rice-ball 🍚:rice 🍧:shaved-ice 🍨:ice-cream 🍦:soft-serve 🎂:birthday-cake 🍰:cake 🧁:cupcake 🍪:cookie 🍩:doughnut 🍫:chocolate 🍬:candy 🍭:lollipop ☕:coffee 🫖:teapot 🍵:tea 🧋:bubble-tea 🥤:cup-straw 🧃:juice 🥛:milk 🍺:beer 🍻:cheers 🍷:wine 🥂:clinking-glasses 🍸:cocktail 🧊:ice'
    ),
  },
  {
    id: 'activities',
    label: prefs.t.issue.emojiActivities,
    emojis: parseEmojiList(
      '⚽:soccer 🏀:basketball 🏈:football ⚾:baseball 🥎:softball 🎾:tennis 🏐:volleyball 🏉:rugby 🥏:flying-disc 🎱:billiards 🏓:ping-pong 🏸:badminton 🥊:boxing-glove 🥋:martial-arts 🛹:skateboard 🛼:roller-skate 🛷:sled ⛸️:ice-skate 🎿:skiing 🏂:snowboard 🏋️:weight-lifting 🤸:cartwheel 🤼:wrestling 🤽:water-polo 🏄:surfing 🚣:rowing 🧗:climbing 🚴:cycling 🏆:trophy 🥇:gold-medal 🥈:silver-medal 🥉:bronze-medal 🏅:medal 🎖️:military-medal 🎗️:reminder-ribbon 🎫:ticket 🎟️:admission 🎪:circus 🎭:performing-arts 🎨:art 🎬:clapper 🎤:microphone 🎧:headphones 🎼:musical-score 🎹:piano 🥁:drum 🎷:saxophone 🎺:trumpet 🎸:guitar 🪕:banjo 🎻:violin 🎲:dice ♟️:chess 🎯:bullseye 🎳:bowling 🎮:video-game 🕹️:joystick 🧩:puzzle-piece'
    ),
  },
  {
    id: 'travel',
    label: prefs.t.issue.emojiTravel,
    emojis: parseEmojiList(
      '🚗:car 🚕:taxi 🚙:suv 🚌:bus 🚎:trolleybus 🏎️:race-car 🚓:police-car 🚑:ambulance 🚒:fire-engine 🚚:truck 🚜:tractor 🛵:scooter 🏍️:motorcycle 🚲:bicycle 🛴:kick-scooter 🚏:bus-stop 🚦:traffic-light 🚥:horizontal-light 🚧:construction 🚨:siren ✈️:airplane 🛫:departure 🛬:arrival 🛩️:small-airplane 🚀:rocket 🛸:flying-saucer 🚁:helicopter ⛵:sailboat 🚤:speedboat 🛥️:motor-boat 🚢:ship ⚓:anchor 🚂:locomotive 🚆:train 🚇:metro 🚉:station 🚊:tram 🚝:monorail 🚞:mountain-railway 🚋:tram-car 🗺️:map 🧭:compass 🏖️:beach 🏝️:island 🏜️:desert 🏕️:camping ⛺:tent 🏔️:mountain ⛰️:mountain 🗻:fuji 🌋:volcano 🏞️:park 🏟️:stadium 🏛️:classical-building 🏗️:building-construction 🧱:brick 🏘️:houses 🏚️:derelict-house 🏠:house 🏡:garden-house 🏢:office 🏬:department-store 🏥:hospital 🏦:bank 🏨:hotel 🏫:school 🏭:factory 🏰:castle 🗼:tower ⛩️:shrine 🕌:mosque 🕍:synagogue ⛪:church'
    ),
  },
  {
    id: 'objects',
    label: prefs.t.issue.emojiObjects,
    emojis: parseEmojiList(
      '⌚:watch 📱:phone 📲:mobile-call 💻:laptop 🖥️:desktop 🖨️:printer ⌨️:keyboard 🖱️:mouse 🖲️:trackball 💽:computer-disk 💾:floppy-disk 💿:cd 📷:camera 📸:camera-flash 📹:video-camera 🎥:movie-camera 📺:television 📻:radio 🎙️:studio-microphone 🎚️:level-slider 🎛️:control-knobs 🧭:compass ⏱️:stopwatch ⏰:alarm-clock ⌛:hourglass 🔋:battery 🪫:low-battery 🔌:electric-plug 💡:light-bulb 🔦:flashlight 🕯️:candle 🧯:fire-extinguisher 🛢️:oil-drum 💸:money-with-wings 💵:dollar 💶:euro 💳:credit-card 🧾:receipt 💎:gem ⚖️:balance-scale 🪜:ladder 🧰:toolbox 🔧:wrench 🔨:hammer ⚒️:pick-hammer 🛠️:tools ⛏️:pickaxe 🔩:nut-bolt ⚙️:gear 🧲:magnet 🪝:hook 🧪:test-tube 🧫:petri-dish 🧬:dna 🔬:microscope 🔭:telescope 📡:satellite-antenna 💊:pill 🩹:bandage 🩺:stethoscope 🚪:door 🪑:chair 🛏️:bed 🛋️:sofa 🚿:shower 🛁:bathtub 🧹:broom 🧺:basket 🧻:toilet-paper 🧼:soap 🪥:toothbrush 🧽:sponge 🧴:lotion 🧷:safety-pin 🧵:thread 🪡:sewing-needle 🧶:yarn 🧸:teddy-bear'
    ),
  },
  {
    id: 'symbols',
    label: prefs.t.issue.emojiSymbols,
    emojis: parseEmojiList(
      '❤️:red-heart 🧡:orange-heart 💛:yellow-heart 💚:green-heart 💙:blue-heart 💜:purple-heart 🖤:black-heart 🤍:white-heart 🤎:brown-heart 💔:broken-heart ❣️:heart-exclamation 💕:two-hearts 💞:revolving-hearts 💓:beating-heart 💗:growing-heart 💖:sparkling-heart 💘:heart-arrow 💝:heart-ribbon 💟:heart-decoration ☮️:peace ☯️:yin-yang ✝️:cross ☪️:star-crescent 🕉️:om ☸️:wheel-dharma ✡️:star-david 🔯:six-pointed-star 🪯:khanda ☦️:orthodox-cross ☢️:radioactive ☣️:biohazard 🆔:id 🔞:no-under-18 ⛔:no-entry 🚫:prohibited ❌:cross-mark ⭕:circle ✅:check 🟢:green-circle 🟡:yellow-circle 🔴:red-circle 🔵:blue-circle 🟣:purple-circle ⚫:black-circle ⚪:white-circle 🟤:brown-circle 🔶:orange-diamond 🔷:blue-diamond 🔺:red-triangle 🔻:down-triangle ⭐:star 🌟:glowing-star ✨:sparkles 💫:dizzy-star 💥:collision 💢:anger 💯:hundred 🔥:fire 🎉:party-popper 🎊:confetti 🎈:balloon 🎁:gift 🏁:checkered-flag 🚩:triangular-flag 🏳️:white-flag 🏴:black-flag 🏳️‍🌈:rainbow-flag 🏴‍☠️:pirate-flag'
    ),
  },
]);

const visibleEmojis = computed(() => {
  const query = emojiQuery.value.trim().toLowerCase();
  const groups = query
    ? emojiGroups.value
    : emojiGroups.value.filter((group) => group.id === activeEmojiGroup.value);
  return groups.flatMap((group) =>
    group.emojis
      .filter(
        (emoji) =>
          !query ||
          emoji.keywords.includes(query) ||
          emoji.character.includes(query) ||
          group.label.toLowerCase().includes(query),
      )
      .map((emoji) => ({ ...emoji, groupLabel: group.label })),
  );
});

let savedRange: Range | null = null;

function rememberSelection() {
  const editor = editorRef.value;
  const selection = window.getSelection();
  if (!editor || !selection?.rangeCount) return;
  const range = selection.getRangeAt(0);
  if (editor.contains(range.commonAncestorContainer)) savedRange = range.cloneRange();
}

function restoreSelection() {
  const editor = editorRef.value;
  if (!editor) return null;
  editor.focus();

  const selection = window.getSelection();
  if (!selection) return null;
  selection.removeAllRanges();
  if (savedRange && editor.contains(savedRange.commonAncestorContainer)) {
    selection.addRange(savedRange);
  } else {
    const range = editor.ownerDocument.createRange();
    range.selectNodeContents(editor);
    range.collapse(false);
    selection.addRange(range);
  }
  return selection;
}

function emitEditorValue() {
  const html = sanitizeRichText(editorRef.value?.innerHTML);
  emit('update:modelValue', html);
  rememberSelection();
}

function syncEditorValue(value: string) {
  const editor = editorRef.value;
  if (!editor) return;
  const html = sanitizeRichText(value);
  if (editor.innerHTML !== html) editor.innerHTML = html;
}

function handleInput() {
  if (props.readonly) return;
  errorMessage.value = '';
  emitEditorValue();
}

function handleEditorClick(event: MouseEvent) {
  const target = event.target;
  if (!(target instanceof Element)) return;
  const anchor = target.closest('a');
  if (!anchor || !editorRef.value?.contains(anchor)) return;

  event.preventDefault();
  event.stopPropagation();
  const href = anchor.getAttribute('href') || '';
  void openExternalLink(href).catch((err) => {
    console.error('Failed to open external link:', err);
    errorMessage.value = prefs.t.issue.richTextLinkOpenError;
  });
}

function handleBlur() {
  if (props.readonly) return;
  emitEditorValue();
  focused.value = false;
  emit('blur');
  void nextTick(() => syncEditorValue(props.modelValue));
}

function runCommand(command: 'bold' | 'italic' | 'underline' | 'insertUnorderedList' | 'insertOrderedList' | 'formatBlock', value?: string) {
  const selection = restoreSelection();
  if (!selection) return;
  document.execCommand(command, false, value);
  handleInput();
}

function insertTextAtSelection(text: string) {
  const editor = editorRef.value;
  const selection = restoreSelection();
  if (!editor || !selection) return;

  const range = selection.getRangeAt(0);
  range.deleteContents();
  const textNode = document.createTextNode(text);
  range.insertNode(textNode);
  range.setStartAfter(textNode);
  range.collapse(true);
  selection.removeAllRanges();
  selection.addRange(range);
  handleInput();
}

function insertHtmlAtSelection(html: string) {
  const editor = editorRef.value;
  const selection = restoreSelection();
  const safeHtml = sanitizeRichText(html);
  if (!editor || !selection || !safeHtml) return;

  const inserted = document.execCommand('insertHTML', false, safeHtml);
  if (!inserted) {
    const range = selection.getRangeAt(0);
    const template = editor.ownerDocument.createElement('template');
    template.innerHTML = safeHtml;
    const lastNode = template.content.lastChild;
    range.deleteContents();
    range.insertNode(template.content);
    if (lastNode) range.setStartAfter(lastNode);
    range.collapse(true);
    selection.removeAllRanges();
    selection.addRange(range);
  }
  handleInput();
}

function insertEmoji(character: string) {
  insertTextAtSelection(character);
  emojiOpen.value = false;
  emojiQuery.value = '';
}

function openImagePicker() {
  rememberSelection();
  imageInputRef.value?.click();
}

function readAsDataUrl(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') resolve(reader.result);
      else reject(new Error(prefs.t.issue.richTextImageReadError));
    };
    reader.onerror = () => reject(new Error(prefs.t.issue.richTextImageReadError));
    reader.readAsDataURL(blob);
  });
}

function escapeAttribute(value: string): string {
  return value
    .replace(/&/g, '&amp;')
    .replace(/"/g, '&quot;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/'/g, '&#39;');
}

async function prepareImage(file: File): Promise<string> {
  if (!SUPPORTED_IMAGE_TYPES.has(file.type)) {
    throw new Error(prefs.t.issue.richTextUnsupportedImage);
  }
  if (file.size > MAX_SOURCE_IMAGE_BYTES) {
    throw new Error(prefs.t.issue.richTextImageLimit);
  }

  let imageBlob: Blob = file;
  if (file.type !== 'image/gif') {
    try {
      const bitmap = await createImageBitmap(file);
      const scale = Math.min(1, MAX_IMAGE_DIMENSION / Math.max(bitmap.width, bitmap.height));
      const canvas = document.createElement('canvas');
      canvas.width = Math.max(1, Math.round(bitmap.width * scale));
      canvas.height = Math.max(1, Math.round(bitmap.height * scale));
      const context = canvas.getContext('2d');
      if (!context) throw new Error(prefs.t.issue.richTextImageReadError);
      context.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
      bitmap.close();
      const compressed = await new Promise<Blob | null>((resolve) =>
        canvas.toBlob(resolve, 'image/webp', 0.82),
      );
      if (!compressed) throw new Error(prefs.t.issue.richTextImageReadError);
      imageBlob = compressed;
    } catch (error) {
      if (error instanceof Error && error.message === prefs.t.issue.richTextImageReadError) {
        throw error;
      }
      throw new Error(prefs.t.issue.richTextImageReadError);
    }
  }

  if (imageBlob.size > MAX_EMBEDDED_IMAGE_BYTES) {
    throw new Error(prefs.t.issue.richTextImageLimit);
  }
  return readAsDataUrl(imageBlob);
}

async function insertImageFiles(files: File[]) {
  for (const file of files) {
    try {
      const source = await prepareImage(file);
      const alt = file.name.replace(/\.[^.]+$/, '').trim() || prefs.t.issue.insertImage;
      insertHtmlAtSelection(`<img src="${source}" alt="${escapeAttribute(alt)}">`);
    } catch (error) {
      errorMessage.value =
        error instanceof Error ? error.message : prefs.t.issue.richTextImageReadError;
      return;
    }
  }
}

function handleImageSelection(event: Event) {
  const input = event.currentTarget;
  if (!(input instanceof HTMLInputElement)) return;
  const files = Array.from(input.files || []);
  input.value = '';
  void insertImageFiles(files);
}

function handlePaste(event: ClipboardEvent) {
  if (props.readonly) return;
  const clipboard = event.clipboardData;
  if (!clipboard) return;

  const images = Array.from(clipboard.items)
    .filter((item) => item.kind === 'file' && item.type.startsWith('image/'))
    .map((item) => item.getAsFile())
    .filter((file): file is File => file !== null);
  if (images.length > 0) {
    event.preventDefault();
    rememberSelection();
    void insertImageFiles(images);
    return;
  }

  const html = clipboard.getData('text/html');
  const text = clipboard.getData('text/plain');
  if (!html && !text) return;
  event.preventDefault();
  insertHtmlAtSelection(html || text);
}

function handleDrop(event: DragEvent) {
  if (props.readonly) return;
  const files = Array.from(event.dataTransfer?.files || []).filter((file) =>
    file.type.startsWith('image/'),
  );
  if (files.length === 0) return;
  event.preventDefault();

  const editor = editorRef.value;
  const range = editor?.ownerDocument.caretRangeFromPoint(event.clientX, event.clientY);
  if (range && editor?.contains(range.startContainer)) savedRange = range.cloneRange();
  void insertImageFiles(files);
}

function normalizeLink(value: string): string | null {
  const trimmed = value.trim();
  if (!trimmed) return null;
  const candidate = /^[a-z][a-z0-9+.-]*:/i.test(trimmed) ? trimmed : `https://${trimmed}`;
  try {
    const url = new URL(candidate);
    return ['http:', 'https:', 'mailto:'].includes(url.protocol) ? url.href : null;
  } catch {
    return null;
  }
}

function insertLink() {
  const href = normalizeLink(linkUrl.value);
  if (!href) {
    errorMessage.value = prefs.t.issue.richTextLinkInvalid;
    return;
  }

  const selection = restoreSelection();
  if (!selection) return;
  if (selection.toString()) {
    document.execCommand('createLink', false, href);
    handleInput();
  } else {
    insertHtmlAtSelection(`<a href="${href}">${href}</a>`);
  }
  linkOpen.value = false;
  linkUrl.value = '';
}

watch(
  () => props.modelValue,
  (value) => {
    if (!focused.value) syncEditorValue(value);
  },
  { flush: 'post' },
);

onMounted(() => syncEditorValue(props.modelValue));
</script>

<template>
  <div class="relative rounded-lg border border-slate-200 bg-white dark:border-slate-700 dark:bg-slate-900">
    <div
      v-if="!readonly"
      class="flex flex-wrap items-center gap-1 border-b border-slate-200 p-1.5 dark:border-slate-700"
      role="toolbar"
      :aria-label="prefs.t.issue.richTextToolbar"
    >
      <button
        type="button"
        :aria-label="prefs.t.issue.bold"
        :title="prefs.t.issue.bold"
        class="rich-text-toolbar-button"
        @mousedown.prevent="rememberSelection"
        @click="runCommand('bold')"
      >
        <Bold class="h-4 w-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        :aria-label="prefs.t.issue.italic"
        :title="prefs.t.issue.italic"
        class="rich-text-toolbar-button"
        @mousedown.prevent="rememberSelection"
        @click="runCommand('italic')"
      >
        <Italic class="h-4 w-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        :aria-label="prefs.t.issue.underline"
        :title="prefs.t.issue.underline"
        class="rich-text-toolbar-button"
        @mousedown.prevent="rememberSelection"
        @click="runCommand('underline')"
      >
        <Underline class="h-4 w-4" aria-hidden="true" />
      </button>
      <span class="mx-1 h-5 w-px bg-slate-200 dark:bg-slate-700" aria-hidden="true" />
      <button
        type="button"
        :aria-label="prefs.t.issue.bulletedList"
        :title="prefs.t.issue.bulletedList"
        class="rich-text-toolbar-button"
        @mousedown.prevent="rememberSelection"
        @click="runCommand('insertUnorderedList')"
      >
        <List class="h-4 w-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        :aria-label="prefs.t.issue.numberedList"
        :title="prefs.t.issue.numberedList"
        class="rich-text-toolbar-button"
        @mousedown.prevent="rememberSelection"
        @click="runCommand('insertOrderedList')"
      >
        <ListOrdered class="h-4 w-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        :aria-label="prefs.t.issue.blockquote"
        :title="prefs.t.issue.blockquote"
        class="rich-text-toolbar-button"
        @mousedown.prevent="rememberSelection"
        @click="runCommand('formatBlock', 'blockquote')"
      >
        <Quote class="h-4 w-4" aria-hidden="true" />
      </button>
      <span class="mx-1 h-5 w-px bg-slate-200 dark:bg-slate-700" aria-hidden="true" />
      <button
        type="button"
        :aria-label="prefs.t.issue.insertLink"
        :title="prefs.t.issue.insertLink"
        :aria-expanded="linkOpen"
        class="rich-text-toolbar-button"
        @mousedown.prevent="rememberSelection"
        @click="linkOpen = !linkOpen; linkUrl = ''; emojiOpen = false"
      >
        <Link class="h-4 w-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        :aria-label="prefs.t.issue.insertEmoji"
        :title="prefs.t.issue.insertEmoji"
        :aria-expanded="emojiOpen"
        class="rich-text-toolbar-button"
        @mousedown.prevent="rememberSelection"
        @click="emojiOpen = !emojiOpen; linkOpen = false"
      >
        <Smile class="h-4 w-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        :aria-label="prefs.t.issue.insertImage"
        :title="prefs.t.issue.insertImage"
        class="rich-text-toolbar-button"
        @mousedown.prevent="rememberSelection"
        @click="openImagePicker"
      >
        <ImagePlus class="h-4 w-4" aria-hidden="true" />
      </button>
      <input
        ref="imageInputRef"
        type="file"
        accept="image/png,image/jpeg,image/gif,image/webp"
        multiple
        class="hidden"
        aria-hidden="true"
        tabindex="-1"
        @change="handleImageSelection"
      />
    </div>

    <div
      ref="editorRef"
      class="rich-text-content rich-text-editor-area min-h-[6rem] max-h-80 overflow-y-auto px-3 py-2 text-sm text-slate-800 outline-none dark:text-slate-100"
      :contenteditable="readonly ? 'false' : 'true'"
      role="textbox"
      aria-multiline="true"
      :aria-label="label"
      :data-placeholder="placeholder"
      @focus="focused = true"
      @blur="handleBlur"
      @input="handleInput"
      @keyup="rememberSelection"
      @mouseup="rememberSelection"
      @paste="handlePaste"
      @click="handleEditorClick"
      @dragover.prevent
      @drop="handleDrop"
      @keydown.esc="emojiOpen = false; linkOpen = false"
    />

    <div
      v-if="linkOpen"
      class="absolute left-2 top-11 z-30 flex w-[min(22rem,calc(100%-1rem))] gap-2 rounded-lg border border-slate-200 bg-white p-2 shadow-xl dark:border-slate-700 dark:bg-slate-900"
    >
      <input
        v-model="linkUrl"
        type="url"
        :aria-label="prefs.t.issue.linkUrl"
        :placeholder="prefs.t.issue.linkUrl"
        class="min-w-0 flex-1 rounded-md border border-slate-200 bg-slate-50 px-2 py-1.5 text-xs outline-none focus:border-blue-500 dark:border-slate-700 dark:bg-slate-800"
        @keydown.enter.prevent="insertLink"
      />
      <button
        type="button"
        class="rounded-md bg-blue-600 px-2.5 py-1.5 text-xs font-medium text-white hover:bg-blue-700"
        @mousedown.prevent="rememberSelection"
        @click="insertLink"
      >
        {{ prefs.t.issue.applyLink }}
      </button>
    </div>

    <div
      v-if="emojiOpen"
      class="absolute left-2 top-11 z-30 w-[min(24rem,calc(100%-1rem))] rounded-lg border border-slate-200 bg-white p-2 shadow-xl dark:border-slate-700 dark:bg-slate-900"
    >
      <input
        v-model="emojiQuery"
        type="search"
        :aria-label="prefs.t.issue.emojiSearch"
        :placeholder="prefs.t.issue.emojiSearch"
        class="mb-2 w-full rounded-md border border-slate-200 bg-slate-50 px-2.5 py-1.5 text-xs outline-none focus:border-blue-500 dark:border-slate-700 dark:bg-slate-800"
      />
      <div v-if="!emojiQuery" class="mb-2 flex gap-1 overflow-x-auto pb-1">
        <button
          v-for="group in emojiGroups"
          :key="group.id"
          type="button"
          :aria-pressed="activeEmojiGroup === group.id"
          class="shrink-0 rounded px-2 py-1 text-[11px] text-slate-600 hover:bg-slate-100 aria-pressed:bg-blue-50 aria-pressed:text-blue-700 dark:text-slate-300 dark:hover:bg-slate-800 dark:aria-pressed:bg-blue-950 dark:aria-pressed:text-blue-300"
          @mousedown.prevent="rememberSelection"
          @click="activeEmojiGroup = group.id"
        >
          {{ group.label }}
        </button>
      </div>
      <div class="grid max-h-48 grid-cols-8 gap-1 overflow-y-auto">
        <button
          v-for="emoji in visibleEmojis"
          :key="`${emoji.character}-${emoji.keywords}`"
          type="button"
          :aria-label="`${prefs.t.issue.insertEmoji}: ${emoji.keywords}`"
          :title="emoji.keywords"
          class="flex h-8 w-8 items-center justify-center rounded text-xl hover:bg-slate-100 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-blue-500 dark:hover:bg-slate-800"
          @mousedown.prevent="rememberSelection"
          @click="insertEmoji(emoji.character)"
        >
          {{ emoji.character }}
        </button>
        <p v-if="visibleEmojis.length === 0" class="col-span-8 py-4 text-center text-xs text-slate-500">
          {{ prefs.t.issue.emojiNoResults }}
        </p>
      </div>
    </div>

    <p v-if="errorMessage" class="border-t border-rose-100 px-3 py-2 text-xs text-rose-600 dark:border-rose-900/50 dark:text-rose-400" role="alert">
      {{ errorMessage }}
    </p>
  </div>
</template>
