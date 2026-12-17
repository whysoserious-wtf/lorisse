// The line, the conversation and the voice for a view: included by the view, it asks
// the program what this app has, then builds them at the bottom of the page.
(() => {
"use strict";
const app = location.pathname.split("/")[1] || "";
if (!/^[a-z0-9-]{1,40}$/.test(app)) return;
const base = "/" + app;
const asked = { cache: "no-store", referrerPolicy: "same-origin" };
const WRITE_LETTERS = 2;
const WRITE_EVERY_MILLISECONDS = 24;
const DONE_MILLISECONDS = 1400;
const lessMotion = window.matchMedia ? window.matchMedia("(prefers-reduced-motion: reduce)") : null;
const BLUE = "var(--cb-blue)";
const ORANGE = "var(--cb-orange)";
const PINK = "var(--cb-pink)";
const GREEN = "var(--cb-green)";

const NO_ANSWER = "Je n'ai pas eu de réponse : rien n'est parti.";
const EVENTS_KEPT = 20;
const PRESS_MILLISECONDS = 2000;
const HEAR_MARGIN_MILLISECONDS = 5000;
const HEAR_DEFAULT_MILLISECONDS = 35000;

function ready(then) {
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", then);
  else then();
}

// A wait given up at its time: the promise races a timer, which throws GAVE_UP.
const GAVE_UP = new Error("no answer in time");
function within(promise, most) {
  let timer = null;
  const late = new Promise((_, refuse) => {
    timer = setTimeout(() => refuse(GAVE_UP), most);
  });
  return Promise.race([promise, late]).finally(() => clearTimeout(timer));
}

// The part's last events, in memory only, gone at reload: a time and a kind,
// never a word said or heard.
const events = [];
function note(what) {
  events.push(new Date().toTimeString().slice(0, 8) + " " + what);
  if (events.length > EVENTS_KEPT) events.shift();
}

fetch(base + "/_talk", asked)
  .then((reply) => (reply.ok ? reply.json() : null))
  .then((talk) => {
    if (talk && talk.line) ready(() => build(talk));
  })
  .catch(() => {});

function made(tag, className, text) {
  const element = document.createElement(tag);
  if (className) element.className = className;
  if (text) element.textContent = text;
  return element;
}

function slowed() {
  return lessMotion !== null && lessMotion.matches;
}

// The one writing step, for an answer and for what she heard: two letters every
// 24 ms, whole at once with less motion asked. A new text that starts like the one
// written goes on from the letters already there; one that differs goes back to the
// first letter that differs; a steady writer (what she heard) never goes back: what
// changed inside the letters shown is put at once, only the new ones are written.
// `paint` only sets text: no layout is read in the loop.
function writer(paint, steady) {
  let goal = [];
  let shown = 0;
  let timer = null;
  let done = null;
  function end() {
    clearInterval(timer);
    timer = null;
    const then = done;
    done = null;
    if (then) then();
  }
  function step() {
    shown = Math.min(goal.length, shown + WRITE_LETTERS);
    paint(goal.slice(0, shown).join(""));
    if (shown >= goal.length) end();
  }
  return {
    to(text, then) {
      const letters = Array.from(text);
      const before = shown;
      let same = 0;
      while (same < shown && same < letters.length && letters[same] === goal[same]) same++;
      goal = letters;
      shown = same;
      if (steady) shown = Math.min(before, letters.length);
      done = then || null;
      if (slowed() || shown >= goal.length) {
        shown = goal.length;
        paint(text);
        end();
        return;
      }
      paint(goal.slice(0, shown).join(""));
      if (timer === null) timer = setInterval(step, WRITE_EVERY_MILLISECONDS);
    },
    whole() {
      if (timer === null) return;
      shown = goal.length;
      paint(goal.join(""));
      end();
    },
    stop() {
      clearInterval(timer);
      timer = null;
      done = null;
      goal = [];
      shown = 0;
    },
  };
}

// Her eye, the site's own, built element by element: a button to talk when the
// app can hear, else a plain face that a touch leaves alone.
function herEye(hears) {
  const eye = made(hears ? "button" : "span", hears ? "lt-eye" : "lt-eye lt-eye-still");
  if (hears) {
    eye.type = "button";
    eye.setAttribute("aria-label", "Parler à Lorisse");
    eye.setAttribute("aria-pressed", "false");
  } else {
    eye.setAttribute("aria-hidden", "true");
  }
  const drawing = made("span", "cb-eye");
  const quarters = [1, 2, 3, 4].map((n) => made("span", "cb-eye-q cb-eye-q--" + n));
  const core = made("span", "cb-eye-core");
  const pupil = made("span", "cb-eye-pupil");
  pupil.appendChild(made("span", "cb-eye-inner"));
  core.appendChild(pupil);
  drawing.append(made("span", "cb-eye-off"), made("span", "cb-eye-off-in"), ...quarters, core);
  eye.appendChild(drawing);
  return { eye, quarters };
}

// Her states, by the eye's colours and one short line that writes itself.
function herFace(quarters, stateLine, hears) {
  const WORDS = {
    rest: hears ? "parler" : "",
    listening: "j'écoute…",
    thinking: "je cherche…",
    writing: "j'écris…",
    done: "voilà.",
  };
  let current = "rest";
  let listening = false;
  let backToRest = null;
  let lineTimer = null;

  function quarter(i, color, work) {
    const q = quarters[i];
    q.style.animation = work ? "lt-eye-work 1s ease-in-out infinite" : "none";
    q.style.background = color || "transparent";
    q.style.opacity = color ? "1" : "0";
  }

  function says(text) {
    clearInterval(lineTimer);
    const letters = Array.from(text);
    if (slowed() || letters.length === 0) {
      stateLine.textContent = text;
      return;
    }
    let shown = 0;
    stateLine.textContent = "";
    lineTimer = setInterval(() => {
      shown += WRITE_LETTERS;
      stateLine.textContent = letters.slice(0, shown).join("");
      if (shown >= letters.length) clearInterval(lineTimer);
    }, WRITE_EVERY_MILLISECONDS);
  }

  // As the mock-up: rest as on the site; listening orange all round; looking the
  // quarters in turn; writing blue; done green a moment.
  function paint(state) {
    if (state === "rest") {
      quarters.forEach((q) => {
        q.style.animation = "";
        q.style.background = "";
        q.style.opacity = "";
      });
      quarter(2, "");
      quarter(3, "");
    }
    if (state === "listening") for (let i = 0; i < 4; i++) quarter(i, ORANGE, true);
    if (state === "thinking") for (let i = 0; i < 4; i++) quarter(i, i === 0 ? BLUE : PINK, i !== 0);
    if (state === "writing") for (let i = 0; i < 4; i++) quarter(i, BLUE, false);
    if (state === "done") for (let i = 0; i < 4; i++) quarter(i, GREEN, false);
    says(WORDS[state]);
  }

  // While she listens the eye stays orange; what else happens is shown after.
  function look(state) {
    clearTimeout(backToRest);
    current = state;
    if (!listening) paint(state);
    if (state === "done") backToRest = setTimeout(() => look("rest"), DONE_MILLISECONDS);
  }

  function listen(on) {
    listening = on;
    paint(on ? "listening" : current);
  }

  paint("rest");
  return { look, listen };
}

// A word as hearings are compared: without case, without the punctuation at its ends.
function wordOf(word) {
  return word.toLowerCase().replace(/^\p{P}+|\p{P}+$/gu, "");
}

function sameWord(a, b) {
  return a !== undefined && b !== undefined && wordOf(a) === wordOf(b);
}

// Hearings merged by words (C-4.13), pure: the settled words, the common beginning of
// the last two hearings, stay, but one that two hearings in a row give otherwise is
// replaced in place; after them, the newest hearing's words, unless it has fewer
// words than shown: then what is shown stays. The stop's hearing does not come here.
function mergeHearing(state, text) {
  const heard = text.split(/\s+/).filter((word) => word !== "");
  const before = state.previous;
  const words = state.words.slice();
  for (let i = 0; i < state.settled; i++) {
    if (!sameWord(heard[i], words[i]) && sameWord(heard[i], before[i])) words[i] = heard[i];
  }
  let common = 0;
  while (sameWord(before[common], heard[common])) common++;
  for (let i = state.settled; i < common; i++) {
    if (!sameWord(words[i], heard[i])) words[i] = heard[i];
  }
  const settled = Math.max(state.settled, common);
  if (heard.length >= words.length) words.splice(settled, words.length - settled, ...heard.slice(settled));
  return { words, settled, previous: heard };
}

const MERGE_CASES = [
  ["je veux", "je veux", "je veux un verre", "je veux un verre", "je veux un verre de vin", "je veux un verre de vin"],
  ["je veux un verre de", "je veux un verre de", "je veux un", "je veux un verre de", "je veux un verre de blanc", "je veux un verre de blanc"],
  ["le vin rouge", "le vin rouge", "le vin rouge est", "le vin rouge est", "le vain rouge est bon", "le vin rouge est bon", "le vain rouge est bon", "le vain rouge est bon"],
  ["Bonjour, Lorisse", "Bonjour, Lorisse", "bonjour Lorisse.", "Bonjour, Lorisse", "bonjour lorisse ça va", "Bonjour, Lorisse ça va"],
  ["un deux trois", "un deux trois", "un deux", "un deux trois", "un deux quatre", "un deux quatre"],
];

// The cases above, run by whoever can run the script: the number that hold.
function mergeChecks() {
  let held = 0;
  for (const steps of MERGE_CASES) {
    let state = { words: [], settled: 0, previous: [] };
    let all = true;
    for (let k = 0; k < steps.length; k += 2) {
      state = mergeHearing(state, steps[k]);
      if (state.words.join(" ") !== steps[k + 1]) all = false;
    }
    if (all) held++;
  }
  return held + "/" + MERGE_CASES.length;
}

function hearingMost(talk) {
  const seconds = Number(talk.hear_seconds);
  return Number.isFinite(seconds) && seconds > 0 ? seconds * 1000 + HEAR_MARGIN_MILLISECONDS : HEAR_DEFAULT_MILLISECONDS;
}

function build(talk) {
  const style = document.createElement("link");
  style.rel = "stylesheet";
  style.href = "/_lorisse/talk.css";
  document.head.appendChild(style);
  const root = made("section");
  root.id = "lorisse-talk";
  root.setAttribute("aria-label", "Parler à Lorisse");
  const box = made("div", "lt-box");
  const head = made("div", "lt-head");
  const allButton = made("button", "lt-all", "toute la conversation");
  allButton.type = "button";
  allButton.setAttribute("aria-expanded", "false");
  allButton.hidden = true;
  const newButton = made("button", "lt-new", "New conversation");
  newButton.type = "button";
  head.append(allButton, newButton);
  const log = made("div", "lt-log");
  log.hidden = true;
  const last = made("div", "lt-last");
  const lastMine = made("p", "lt-last-mine");
  const lastAnswer = made("p", "lt-last-answer");
  lastAnswer.setAttribute("aria-live", "polite");
  last.append(lastMine, lastAnswer);
  const hears = Boolean(talk.button);
  const { eye, quarters } = herEye(hears);
  const stateLine = made("p", "lt-state");
  const faceBox = made("div", "lt-face");
  faceBox.append(eye, stateLine);
  const face = herFace(quarters, stateLine, hears);
  const main = made("div", "lt-main");
  main.appendChild(last);
  const eventsBox = made("div", "lt-events");
  eventsBox.hidden = true;
  main.appendChild(eventsBox);
  const now = made("div", "lt-now");
  now.append(faceBox, main);
  const footer = made("footer");
  const field = made("textarea");
  field.rows = 1;
  field.setAttribute("aria-label", "Your sentence");
  field.placeholder = "Write here";
  const sendButton = made("button", "lt-send", "Send");
  sendButton.type = "button";
  let voiceLine = null;
  if (hears) {
    voiceLine = made("p", "lt-voice-line");
    voiceLine.setAttribute("aria-live", "polite");
    voiceLine.hidden = true;
    main.appendChild(voiceLine);
  }
  footer.append(field, sendButton);
  box.append(head, log, now, footer);
  root.appendChild(box);
  document.body.appendChild(root);

  let conversation = null;
  let first = true;
  let running = false;
  let open = false;
  let anything = false;
  let writing = null;
  let following = false;
  let ears = null;

  // Room at the bottom of the page, so the view's last lines scroll above the part;
  // set only when the part's height really changed, never at each letter.
  const ownRoom = parseFloat(getComputedStyle(document.body).paddingBottom) || 0;
  let roomGiven = -1;
  function room() {
    const height = root.offsetHeight;
    if (height === roomGiven) return;
    roomGiven = height;
    document.body.style.paddingBottom = ownRoom + height + "px";
  }
  if (typeof ResizeObserver === "function") new ResizeObserver(room).observe(root);
  window.addEventListener("resize", room);
  room();

  // The screen's keyboard shrinks the visible page, not the window: the part is
  // lifted to the visible bottom, and its limits follow the visible height.
  // Where visualViewport is missing, the fixed bottom of before.
  const viewport = window.visualViewport;
  if (viewport) {
    let lifted = -1;
    let visible = -1;
    const keepAbove = () => {
      const lift = Math.max(0, Math.round(document.documentElement.clientHeight - viewport.height - viewport.offsetTop));
      const height = Math.round(viewport.height);
      if (lift !== lifted) {
        lifted = lift;
        root.style.transform = lift > 0 ? "translateY(" + -lift + "px)" : "";
      }
      if (height !== visible) {
        visible = height;
        root.style.setProperty("--lt-visible", height + "px");
      }
    };
    viewport.addEventListener("resize", keepAbove);
    viewport.addEventListener("scroll", keepAbove);
    keepAbove();
  }

  // The line grows with its text up to a third of the screen (the style's limit),
  // on his typing and when a text lands in it; never while a guess writes.
  function fitField() {
    if (field.hidden) return;
    field.style.height = "auto";
    field.style.height = field.scrollHeight + field.offsetHeight - field.clientHeight + "px";
  }
  field.addEventListener("input", fitField);

  // The end of what writes is followed once a frame at most, outside the loop.
  function follow() {
    if (following) return;
    following = true;
    requestAnimationFrame(() => {
      following = false;
      if (writing !== null) lastAnswer.scrollTop = lastAnswer.scrollHeight;
      if (open) log.scrollTop = log.scrollHeight;
      fitLast();
    });
  }

  // The fade says there is more of the last answer above or below what is shown.
  function fitLast() {
    const above = lastAnswer.scrollTop > 1;
    const below = lastAnswer.scrollTop + lastAnswer.clientHeight < lastAnswer.scrollHeight - 1;
    lastAnswer.classList.toggle("lt-above", above);
    lastAnswer.classList.toggle("lt-below", below);
  }

  // The last sentence on one line and the last answer, or the whole conversation.
  function setOpen(on) {
    open = on;
    eventsBox.hidden = true;
    log.hidden = !on;
    last.hidden = on;
    allButton.setAttribute("aria-expanded", on ? "true" : "false");
    allButton.classList.toggle("open", on);
    if (on) log.scrollTop = log.scrollHeight;
    else fitLast();
  }

  // An answer writes itself as text, a few letters at a time, into each place
  // it shows, a thin cursor after it; with less motion asked, whole at once.
  function write(text, places) {
    finishWriting(false);
    const letters = Array.from(text);
    if (slowed() || letters.length === 0) {
      for (const place of places) place.textContent = text;
      lastAnswer.scrollTop = 0;
      fitLast();
      face.look("done");
      return;
    }
    face.look("writing");
    const nodes = places.map((place) => {
      const node = document.createTextNode("");
      const cursor = made("span", "lt-cursor");
      cursor.setAttribute("aria-hidden", "true");
      place.replaceChildren(node, cursor);
      return node;
    });
    lastAnswer.setAttribute("aria-busy", "true");
    const pen = writer((part) => { for (const node of nodes) node.data = part; follow(); });
    writing = { text, places, pen };
    pen.to(text, () => finishWriting(false));
  }

  // The answer being written, put whole; touched, it is shown from its start.
  function finishWriting(touched) {
    if (writing === null) return;
    const { text, places, pen } = writing;
    writing = null;
    pen.stop();
    for (const place of places) place.textContent = text;
    lastAnswer.removeAttribute("aria-busy");
    lastAnswer.scrollTop = touched ? 0 : lastAnswer.scrollHeight;
    fitLast();
    face.look("done");
  }

  // Every line of the conversation is put in as text, never as HTML.
  function show(kind, text) {
    const line = made("p", "said " + kind);
    line.textContent = text;
    log.appendChild(line);
    log.scrollTop = log.scrollHeight;
    anything = true;
    allButton.hidden = false;
    if (kind === "mine") {
      finishWriting(false);
      lastMine.textContent = text;
      lastAnswer.replaceChildren();
      lastAnswer.className = "lt-last-answer";
    } else {
      lastAnswer.className = "lt-last-answer " + kind;
      if (kind === "answer") write(text, [line, lastAnswer]);
      else {
        lastAnswer.textContent = text;
        face.look("rest");
      }
    }
    setOpen(open);
  }

  // Read-only, not disabled: a disabled field loses its focus and the tablet's
  // keyboard closes, then opens again at the answer.
  function setRunning(on) {
    running = on;
    field.readOnly = on;
    field.classList.toggle("lt-wait", on);
    sendButton.disabled = on;
    newButton.disabled = on;
  }

  // A request of the recording gives its AbortController's signal, to be given up.
  function post(path, body, headers, signal) {
    return fetch(base + path, Object.assign({
      method: "POST",
      headers: Object.assign({ "X-Page-Token": talk.token }, headers || {}),
      body: body,
      signal: signal,
    }, asked));
  }

  async function begin() {
    const reply = await post("/new", "");
    const text = (await reply.text()).trim();
    if (!reply.ok) {
      show("failed", text);
      return false;
    }
    conversation = text;
    first = true;
    return true;
  }

  // Every sentence leaves by here: the line is emptied at once, back to one line.
  // If the conversation cannot even begin, nothing left: the line gets it back.
  async function sendLine() {
    const sentence = field.value;
    if (running || sentence.trim() === "") return;
    const focused = document.activeElement === field;
    setRunning(true);
    field.value = "";
    fitField();
    let left = false;
    try {
      if (conversation === null && !(await begin())) return;
      show("mine", sentence);
      face.look("thinking");
      left = true;
      note("sentence sent");
      const began = Date.now();
      const reply = await post("/ask", sentence, {
        "Content-Type": "text/plain; charset=utf-8",
        "X-Conversation": conversation,
        "X-First": first ? "yes" : "no",
      });
      const text = await reply.text();
      note("answer received " + reply.status + " in " + (Date.now() - began) + " ms");
      if (reply.status === 200 || reply.status === 502 || reply.status === 504) first = false;
      if (reply.ok) show("answer", text);
      else show("failed", text.trim());
    } catch (error) {
      show("failed", "The page could not reach the program.");
    } finally {
      if (!left) {
        field.value = sentence;
        fitField();
      }
      setRunning(false);
      if (focused) field.focus();
    }
  }

  // Send while she listens: the recording stops, the hearing of the whole sound is
  // awaited, and only a text it gave leaves; a refusal or a failure sends nothing.
  async function say() {
    if (running) return;
    if (ears !== null && ears.listening()) {
      setRunning(true);
      let heard = false;
      try {
        heard = await ears.stopToSend();
      } finally {
        setRunning(false);
      }
      if (!heard) return;
    }
    await sendLine();
  }

  sendButton.addEventListener("click", say);
  // A touch on Send leaves the focus in the line: the tablet's keyboard stays put.
  sendButton.addEventListener("mousedown", (event) => event.preventDefault());
  field.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && !event.shiftKey && !event.isComposing) {
      event.preventDefault();
      say();
    }
  });
  newButton.addEventListener("click", () => {
    if (running) return;
    conversation = null;
    first = true;
    finishWriting(false);
    face.look("rest");
    log.replaceChildren();
    lastMine.replaceChildren();
    lastAnswer.replaceChildren();
    anything = false;
    allButton.hidden = true;
    setOpen(false);
    field.focus();
  });
  allButton.addEventListener("click", () => setOpen(!open));
  lastAnswer.addEventListener("click", () => finishWriting(true));
  lastAnswer.addEventListener("scroll", fitLast);
  log.addEventListener("click", () => finishWriting(true));

  // For the owner: a long press of two seconds on her state line shows the part's
  // last events in place of the answer; a touch on them closes them.
  let pressTimer = null;
  function showEvents() {
    const lines = events.length === 0 ? ["—"] : events;
    eventsBox.replaceChildren(...lines.map((line) => made("p", "", line)));
    eventsBox.hidden = false;
    last.hidden = true;
    log.hidden = true;
  }
  function pressEnds() {
    clearTimeout(pressTimer);
    pressTimer = null;
  }
  stateLine.addEventListener("pointerdown", () => {
    pressEnds();
    pressTimer = setTimeout(showEvents, PRESS_MILLISECONDS);
  });
  for (const end of ["pointerup", "pointerleave", "pointercancel"]) stateLine.addEventListener(end, pressEnds);
  stateLine.addEventListener("contextmenu", (event) => event.preventDefault());
  eventsBox.addEventListener("click", () => {
    eventsBox.hidden = true;
    eventsBox.replaceChildren();
    setOpen(open);
  });
  if (hears) ears = voice(eye, voiceLine, field, post, face, fitField, hearingMost(talk));
}

// The voice: one touch on her eye records, the next stops; the sound goes to /hear
// as a WAV of 16 kHz, one channel, 16 bits; the text comes back into the field, never
// sent by itself (Send while she listens is his gesture). While it records, the sound so far goes to the same /hear now and then, and
// its text writes itself after the field's own as a guess, which the stop replaces.
function voice(eyeButton, voiceLine, field, post, face, fitField, hearMost) {
  const MOST_MILLISECONDS = 60000;
  const GUESS_EVERY_MILLISECONDS = 1500;
  const GUESS_LEAST_SECONDS = 1;
  const CLOSE_MILLISECONDS = 1000;
  const GUESS_AT_STOP_MILLISECONDS = 3000;
  const GUESS_MILLISECONDS = 8000;
  const MICROPHONE_MILLISECONDS = 10000;
  const RESAMPLE_MILLISECONDS = 5000;
  let recording = null;
  let voiceBusy = false;
  let guessing = null;
  let guessAbort = null;
  let guessLeft = 0;
  let stopping = null;
  let hurry = false;
  let toLine = false;
  let askedBy = "";
  let followingHeard = false;
  let merged = { words: [], settled: 0, previous: [] };
  let cut = 0;
  const heardLine = made("div", "lt-heard");
  heardLine.setAttribute("aria-live", "polite");
  heardLine.tabIndex = -1;
  heardLine.hidden = true;
  field.after(heardLine);
  const settledText = document.createTextNode("");
  const guessText = document.createTextNode("");
  const waiting = made("span", "lt-listening");
  const caret = made("span", "lt-caret");
  caret.setAttribute("aria-hidden", "true");
  const pen = writer((part) => { paintHeard(part); followHeard(); }, true);

  // The settled words in the field's tone, the rest in the guess's lighter one;
  // "j'écoute…" until a first letter is shown.
  function paintHeard(part) {
    settledText.data = part.slice(0, cut);
    guessText.data = part.slice(cut);
    waiting.hidden = part !== "";
  }

  function followHeard() {
    if (followingHeard) return;
    followingHeard = true;
    requestAnimationFrame(() => {
      followingHeard = false;
      heardLine.scrollTop = heardLine.scrollHeight;
    });
  }

  function voiceSays(text, failed) {
    voiceLine.textContent = text;
    voiceLine.className = failed ? "lt-voice-line failed" : "lt-voice-line";
    voiceLine.hidden = text === "";
  }

  // What she heard goes after the field's own text, a space between.
  function lead(heard) {
    return heard === "" || field.value === "" ? heard : " " + heard;
  }

  // A hearing merged with what is shown, by words: the line only grows.
  function showGuess(text) {
    merged = mergeHearing(merged, text);
    cut = merged.settled === 0 ? 0 : lead(merged.words.slice(0, merged.settled).join(" ")).length;
    const guess = merged.words.join(" ");
    pen.to(lead(guess));
  }

  // The field's own text, then what she heard, all as text, in a box of the field's
  // height: it scrolls inside it, it never grows. "j'écoute…" and the caret at once.
  function guessOn() {
    heardLine.style.height = field.offsetHeight + "px";
    field.readOnly = true;
    field.hidden = true;
    pen.stop();
    merged = { words: [], settled: 0, previous: [] };
    cut = 0;
    settledText.data = "";
    guessText.data = "";
    waiting.textContent = lead("j'écoute…");
    waiting.hidden = false;
    const guessed = made("span", "lt-guess");
    guessed.appendChild(guessText);
    const settled = made("span");
    settled.appendChild(settledText);
    heardLine.replaceChildren(made("span", "", field.value), settled, guessed, waiting, caret);
    heardLine.hidden = false;
  }

  function guessOff() {
    pen.stop();
    heardLine.hidden = true;
    heardLine.replaceChildren();
    field.hidden = false;
    field.readOnly = false;
  }

  function joined(chunks) {
    const length = chunks.reduce((sum, chunk) => sum + chunk.length, 0);
    const samples = new Float32Array(length);
    let at = 0;
    for (const chunk of chunks) {
      samples.set(chunk, at);
      at += chunk.length;
    }
    return samples;
  }

  // One guess at a time, a second and a half after the last left, none before a second.
  function guessNow() {
    const now = Date.now();
    if (recording === null || guessing !== null || now - guessLeft < GUESS_EVERY_MILLISECONDS) return;
    const rate = recording.context.sampleRate;
    const samples = joined(recording.chunks);
    if (samples.length < rate * GUESS_LEAST_SECONDS) return;
    guessLeft = now;
    const mine = recording;
    guessing = guessSound(samples, rate, mine).finally(() => {
      guessing = null;
    });
  }

  // A guess that fails says nothing and changes nothing (C-7.6). Its request is
  // given up after GUESS_MILLISECONDS; an answer after the stop is ignored.
  async function guessSound(samples, rate, mine) {
    const control = new AbortController();
    let timer = null;
    let late = false;
    guessAbort = control;
    try {
      const wav = await toWav(samples, rate);
      if (recording !== mine) return;
      timer = setTimeout(() => {
        late = true;
        control.abort();
      }, GUESS_MILLISECONDS);
      const began = Date.now();
      note("guess sent");
      const reply = await post("/hear", wav, { "Content-Type": "audio/wav" }, control.signal);
      const text = (await reply.text()).trim();
      note("guess answered " + reply.status + " in " + (Date.now() - began) + " ms");
      if (reply.ok && text !== "" && recording === mine) showGuess(text);
    } catch (error) {
      if (late) note("wait given up: guess");
    } finally {
      clearTimeout(timer);
      if (guessAbort === control) guessAbort = null;
    }
  }

  // The microphone, asked at each recording, waited for at most its time; a stream
  // given after that is stopped at once, so the device's light goes out.
  function microphone() {
    const asking = navigator.mediaDevices.getUserMedia({ audio: true });
    return within(asking, MICROPHONE_MILLISECONDS).catch((error) => {
      if (error === GAVE_UP) asking.then((stream) => stream.getTracks().forEach((track) => track.stop()), () => {});
      throw error;
    });
  }

  // At the stop, a guess in flight is waited for at most its time; then it is
  // dropped: its request aborted, its answer, if it comes, ignored.
  async function guessingEnds() {
    try {
      await within(guessing, GUESS_AT_STOP_MILLISECONDS);
    } catch (error) {
      note("wait given up: guess at the stop");
      if (guessAbort !== null) guessAbort.abort();
    }
  }

  // Whatever is thrown, the voice is free again at the end (the finally).
  async function startRecording() {
    voiceBusy = true;
    hurry = false;
    toLine = false;
    note("start");
    try {
      let stream;
      try {
        stream = await microphone();
      } catch (error) {
        voiceBusy = false;
        if (error === GAVE_UP) note("wait given up: microphone");
        voiceSays(error === GAVE_UP ? NO_ANSWER : "The browser refuses the microphone: nothing recorded.", true);
        face.look("rest");
        return;
      }
      let context, source, processor;
      try {
        context = new AudioContext();
        // Made after a wait, a browser may start it suspended: it would record nothing.
        if (context.state === "suspended") context.resume().catch(() => {});
        source = context.createMediaStreamSource(stream);
        processor = context.createScriptProcessor(4096, 1, 1);
      } catch (error) {
        stream.getTracks().forEach((track) => track.stop());
        if (context) context.close().catch(() => {});
        voiceBusy = false;
        voiceSays("The browser cannot record here: nothing recorded.", true);
        face.look("rest");
        return;
      }
      const chunks = [];
      processor.onaudioprocess = (event) => chunks.push(new Float32Array(event.inputBuffer.getChannelData(0)));
      source.connect(processor);
      processor.connect(context.destination);
      const timer = setTimeout(stop, MOST_MILLISECONDS);
      const ticker = setInterval(guessNow, 250);
      recording = { stream, context, source, processor, chunks, timer, ticker };
      guessLeft = 0;
      eyeButton.classList.add("recording");
      eyeButton.setAttribute("aria-pressed", "true");
      guessOn();
      voiceSays("", false);
      face.listen(true);
    } finally {
      voiceBusy = false;
    }
  }

  // The recording is undone first, before anything can fail: its timers cleared,
  // the microphone's tracks stopped, the eye no longer listening.
  async function stopRecording() {
    if (recording === null) return false;
    const { stream, context, source, processor, chunks, timer, ticker } = recording;
    recording = null;
    voiceBusy = true;
    clearTimeout(timer);
    clearInterval(ticker);
    processor.onaudioprocess = null;
    stream.getTracks().forEach((track) => track.stop());
    eyeButton.classList.remove("recording");
    eyeButton.setAttribute("aria-pressed", "false");
    face.listen(false);
    waiting.remove();
    caret.remove();
    face.look("thinking");
    const rate = context.sampleRate;
    try {
      processor.disconnect();
      source.disconnect();
      await within(context.close(), CLOSE_MILLISECONDS);
    } catch (error) {
      // A context that will not close, or not in its time, still leaves the sound to hear.
      if (error === GAVE_UP) note("wait given up: close");
    }
    if (guessing !== null) await guessingEnds();
    const samples = joined(chunks);
    if (samples.length === 0) return given("", false);
    let wav;
    try {
      wav = await within(toWav(samples, rate), RESAMPLE_MILLISECONDS);
    } catch (error) {
      if (error === GAVE_UP) note("wait given up: sound");
      return given(error === GAVE_UP ? NO_ANSWER : "The page could not make the sound: nothing sent.", true);
    }
    return await hearSound(wav);
  }

  async function toWav(samples, rate) {
    const frames = Math.max(1, Math.round((samples.length * 16000) / rate));
    const offline = new OfflineAudioContext(1, frames, 16000);
    const buffer = offline.createBuffer(1, samples.length, rate);
    buffer.copyToChannel(samples, 0);
    const source = offline.createBufferSource();
    source.buffer = buffer;
    source.connect(offline.destination);
    source.start();
    const heard = (await offline.startRendering()).getChannelData(0);
    source.disconnect();
    const view = new DataView(new ArrayBuffer(44 + heard.length * 2));
    const word = (offset, text) => {
      for (let i = 0; i < text.length; i++) view.setUint8(offset + i, text.charCodeAt(i));
    };
    word(0, "RIFF");
    view.setUint32(4, 36 + heard.length * 2, true);
    word(8, "WAVE");
    word(12, "fmt ");
    view.setUint32(16, 16, true);
    view.setUint16(20, 1, true);
    view.setUint16(22, 1, true);
    view.setUint32(24, 16000, true);
    view.setUint32(28, 32000, true);
    view.setUint16(32, 2, true);
    view.setUint16(34, 16, true);
    word(36, "data");
    view.setUint32(40, heard.length * 2, true);
    for (let i = 0; i < heard.length; i++) {
      const s = Math.max(-1, Math.min(1, heard[i]));
      view.setInt16(44 + i * 2, s < 0 ? s * 0x8000 : s * 0x7fff, true);
    }
    return new Blob([view], { type: "audio/wav" });
  }

  // A stop that ends with nothing heard: the line his again, as it was.
  function given(text, failed) {
    guessOff();
    voiceBusy = false;
    voiceSays(text, failed);
    face.look("rest");
    if (toLine) field.focus();
    return false;
  }

  // Stopped by her eye, the line, Send or the minute: one stop at a time, whose
  // promise says whether the text of the whole sound is now in the field. After
  // it, every flag is back as before a recording, even when the stop broke.
  function stop() {
    if (stopping === null && recording !== null) {
      note("stop asked by " + (askedBy || "the minute"));
      stopping = stopRecording()
        .catch(() => {
          eyeButton.disabled = false;
          return given("The page could not stop the recording cleanly.", true);
        })
        .finally(() => {
          stopping = null;
          hurry = false;
          toLine = false;
          askedBy = "";
          voiceBusy = false;
          eyeButton.disabled = false;
        });
    }
    return stopping === null ? Promise.resolve(false) : stopping;
  }

  // The text of the whole sound writes itself where the guess was, by the same
  // step as an answer; with Send waiting, it is put whole, for it leaves at once.
  function writeHeard(text) {
    cut = 0;
    return new Promise((then) => {
      pen.to(lead(text), then);
      if (hurry) pen.whole();
    });
  }

  // Then it lands in the field, and the promise is true; or the line says why
  // not, the field keeps what it held, and the promise is false.
  // Given up after the app's own time for a hearing and a margin: the line says so.
  async function hearSound(wav) {
    eyeButton.disabled = true;
    let heard = false;
    const control = new AbortController();
    const timer = setTimeout(() => control.abort(), hearMost);
    const began = Date.now();
    try {
      const reply = await post("/hear", wav, { "Content-Type": "audio/wav" }, control.signal);
      const text = (await reply.text()).trim();
      clearTimeout(timer);
      note("hearing answered " + reply.status + " in " + (Date.now() - began) + " ms");
      if (reply.ok) await writeHeard(text);
      guessOff();
      if (reply.ok) {
        if (text !== "") field.value = field.value === "" ? text : field.value + " " + text;
        fitField();
        voiceSays("", false);
        face.look(hurry ? "thinking" : "done");
        heard = true;
      } else if (reply.status === 422) {
        voiceSays("Another voice: nothing written.", true);
        face.look("rest");
      } else {
        voiceSays(text, true);
        face.look("rest");
      }
    } catch (error) {
      guessOff();
      if (control.signal.aborted) note("wait given up: hearing");
      voiceSays(control.signal.aborted ? NO_ANSWER : "The page could not reach the program.", true);
      face.look("rest");
    } finally {
      clearTimeout(timer);
      voiceBusy = false;
      eyeButton.disabled = false;
    }
    if (!hurry) field.focus();
    return heard;
  }

  // A touch on the line, or on the guess, while she listens: the same stop as her
  // eye's, then the line is his, focused, to correct; nothing is sent.
  function stopToLine() {
    if (recording === null && stopping === null) return;
    toLine = true;
    if (stopping === null) askedBy = "the line";
    stop();
  }
  heardLine.addEventListener("pointerdown", stopToLine);
  heardLine.addEventListener("focus", stopToLine);
  field.addEventListener("pointerdown", stopToLine);
  field.addEventListener("focus", stopToLine);

  eyeButton.addEventListener("click", () => {
    askedBy = "her eye";
    if (recording !== null) stop();
    else if (!voiceBusy && stopping === null) startRecording();
    if (stopping === null) askedBy = "";
  });

  return {
    listening: () => recording !== null || stopping !== null,
    // Send while she listens: a guess still writing is put whole, and so will be
    // the text of the whole sound.
    stopToSend() {
      hurry = true;
      pen.whole();
      if (stopping === null) askedBy = "Send";
      return stop();
    },
  };
}
})();
