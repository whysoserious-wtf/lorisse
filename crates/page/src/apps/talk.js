// The line, the conversation and the voice for a view: included by the view, it asks
// the program what this app has, then builds them at the bottom of the page.
(() => {
"use strict";
const app = location.pathname.split("/")[1] || "";
if (!/^[a-z0-9-]{1,40}$/.test(app)) return;
const base = "/" + app;
const asked = { cache: "no-store", referrerPolicy: "same-origin" };
const SVG = "http://www.w3.org/2000/svg";

function ready(then) {
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", then);
  else then();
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

function drawn(tag, attributes) {
  const element = document.createElementNS(SVG, tag);
  for (const name of Object.keys(attributes)) element.setAttribute(name, attributes[name]);
  return element;
}

function micButton() {
  const button = made("button", "lt-mic");
  button.type = "button";
  button.setAttribute("aria-label", "Speak");
  button.setAttribute("aria-pressed", "false");
  const svg = drawn("svg", { viewBox: "0 0 24 24", width: "36", height: "36", "aria-hidden": "true" });
  svg.appendChild(drawn("rect", { x: "9", y: "2.5", width: "6", height: "12", rx: "3", fill: "currentColor" }));
  svg.appendChild(drawn("path", {
    d: "M5.5 11a6.5 6.5 0 0 0 13 0M12 17.5V21M8.5 21h7", fill: "none",
    stroke: "currentColor", "stroke-width": "2", "stroke-linecap": "round",
  }));
  button.appendChild(svg);
  return button;
}

function build(talk) {
  const style = document.createElement("link");
  style.rel = "stylesheet";
  style.href = "/_lorisse/talk.css";
  document.head.appendChild(style);
  const root = made("section");
  root.id = "lorisse-talk";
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
  last.hidden = true;
  const lastMine = made("p", "lt-last-mine");
  const lastAnswer = made("p", "lt-last-answer");
  lastAnswer.setAttribute("aria-live", "polite");
  last.append(lastMine, lastAnswer);
  const waiting = made("p", "lt-waiting", "The agent is answering…");
  waiting.hidden = true;
  const footer = made("footer", talk.button ? "voice" : "");
  const field = made("textarea");
  field.rows = 2;
  field.setAttribute("aria-label", "Your sentence");
  field.placeholder = "Write here";
  const sendButton = made("button", "lt-send", "Send");
  sendButton.type = "button";
  root.append(head, log, last, waiting);
  let voiceLine = null;
  let mic = null;
  if (talk.button) {
    voiceLine = made("p", "lt-voice-line");
    voiceLine.setAttribute("aria-live", "polite");
    voiceLine.hidden = true;
    root.appendChild(voiceLine);
    mic = micButton();
    footer.appendChild(mic);
  }
  footer.append(field, sendButton);
  root.appendChild(footer);
  document.body.appendChild(root);

  let conversation = null;
  let first = true;
  let running = false;
  let open = false;
  let anything = false;
  let writing = null;
  const WRITE_LETTERS = 2;
  const WRITE_EVERY_MILLISECONDS = 24;
  const lessMotion = window.matchMedia ? window.matchMedia("(prefers-reduced-motion: reduce)") : null;

  // Room at the bottom of the page, so the view's last lines scroll above the part.
  const ownRoom = parseFloat(getComputedStyle(document.body).paddingBottom) || 0;
  function room() {
    document.body.style.paddingBottom = ownRoom + root.offsetHeight + "px";
  }
  if (typeof ResizeObserver === "function") new ResizeObserver(room).observe(root);
  window.addEventListener("resize", room);
  room();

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
    log.hidden = !on;
    last.hidden = on || !anything;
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
    if ((lessMotion !== null && lessMotion.matches) || letters.length === 0) {
      for (const place of places) place.textContent = text;
      lastAnswer.scrollTop = 0;
      fitLast();
      return;
    }
    const nodes = places.map((place) => {
      const node = document.createTextNode("");
      const cursor = made("span", "lt-cursor");
      cursor.setAttribute("aria-hidden", "true");
      place.replaceChildren(node, cursor);
      return node;
    });
    lastAnswer.setAttribute("aria-busy", "true");
    let shown = 0;
    let part = "";
    const step = () => {
      part += letters.slice(shown, shown + WRITE_LETTERS).join("");
      shown += WRITE_LETTERS;
      for (const node of nodes) node.data = part;
      lastAnswer.scrollTop = lastAnswer.scrollHeight;
      if (open) log.scrollTop = log.scrollHeight;
      fitLast();
      if (shown >= letters.length) finishWriting(false);
    };
    writing = { text, places, timer: setInterval(step, WRITE_EVERY_MILLISECONDS) };
  }

  // The answer being written, put whole; touched, it is shown from its start.
  function finishWriting(touched) {
    if (writing === null) return;
    clearInterval(writing.timer);
    for (const place of writing.places) place.textContent = writing.text;
    writing = null;
    lastAnswer.removeAttribute("aria-busy");
    if (touched) lastAnswer.scrollTop = 0;
    fitLast();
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
      else lastAnswer.textContent = text;
    }
    setOpen(open);
  }

  function setRunning(on) {
    running = on;
    field.disabled = on;
    sendButton.disabled = on;
    newButton.disabled = on;
    waiting.hidden = !on;
  }

  function post(path, body, headers) {
    return fetch(base + path, Object.assign({
      method: "POST",
      headers: Object.assign({ "X-Page-Token": talk.token }, headers || {}),
      body: body,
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

  async function say() {
    const sentence = field.value;
    if (running || sentence.trim() === "") return;
    setRunning(true);
    try {
      if (conversation === null && !(await begin())) return;
      show("mine", sentence);
      field.value = "";
      const reply = await post("/ask", sentence, {
        "Content-Type": "text/plain; charset=utf-8",
        "X-Conversation": conversation,
        "X-First": first ? "yes" : "no",
      });
      const text = await reply.text();
      if (reply.status === 200 || reply.status === 502 || reply.status === 504) first = false;
      if (reply.ok) show("answer", text);
      else show("failed", text.trim());
    } catch (error) {
      show("failed", "The page could not reach the program.");
    } finally {
      setRunning(false);
      field.focus();
    }
  }

  sendButton.addEventListener("click", say);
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
  if (mic !== null) voice(mic, voiceLine, field, post);
}

// The voice: one touch records, the next stops; the sound goes to /hear as a
// WAV of 16 kHz, one channel, 16 bits; the text comes back into the field, never sent.
// While it records, the sound so far goes to the same /hear now and then, and
// its text is shown after the field's own as a guess, which the stop replaces.
function voice(micButton, voiceLine, field, post) {
  const MOST_MILLISECONDS = 60000;
  const GUESS_EVERY_MILLISECONDS = 1500;
  const GUESS_LEAST_SECONDS = 1;
  let recording = null;
  let voiceBusy = false;
  let guessing = null;
  let guessLeft = 0;
  const heardLine = made("div", "lt-heard");
  heardLine.setAttribute("aria-live", "polite");
  heardLine.hidden = true;
  field.after(heardLine);

  function voiceSays(text, failed) {
    voiceLine.textContent = text;
    voiceLine.className = failed ? "lt-voice-line failed" : "lt-voice-line";
    voiceLine.hidden = text === "";
  }

  // The field's own text, then the guess in its lighter tone; both as text.
  function showGuess(guess) {
    const own = made("span");
    own.textContent = field.value;
    const guessed = made("span", "lt-guess");
    guessed.textContent = guess === "" || field.value === "" ? guess : " " + guess;
    heardLine.replaceChildren(own, guessed);
  }

  function guessOn() {
    field.readOnly = true;
    field.hidden = true;
    heardLine.hidden = false;
    showGuess("");
  }

  function guessOff() {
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

  // A guess that fails says nothing and changes nothing (C-7.6).
  async function guessSound(samples, rate, mine) {
    try {
      const wav = await toWav(samples, rate);
      if (recording !== mine) return;
      const reply = await post("/hear", wav, { "Content-Type": "audio/wav" });
      const text = (await reply.text()).trim();
      if (reply.ok && text !== "" && recording === mine) showGuess(text);
    } catch (error) {
      return;
    }
  }

  async function startRecording() {
    voiceBusy = true;
    let stream;
    try {
      stream = await navigator.mediaDevices.getUserMedia({ audio: true });
    } catch (error) {
      voiceBusy = false;
      voiceSays("The browser refuses the microphone: nothing recorded.", true);
      return;
    }
    let context, source, processor;
    try {
      context = new AudioContext();
      source = context.createMediaStreamSource(stream);
      processor = context.createScriptProcessor(4096, 1, 1);
    } catch (error) {
      stream.getTracks().forEach((track) => track.stop());
      voiceBusy = false;
      voiceSays("The browser cannot record here: nothing recorded.", true);
      return;
    }
    const chunks = [];
    processor.onaudioprocess = (event) => chunks.push(new Float32Array(event.inputBuffer.getChannelData(0)));
    source.connect(processor);
    processor.connect(context.destination);
    const timer = setTimeout(stopRecording, MOST_MILLISECONDS);
    const ticker = setInterval(guessNow, 250);
    recording = { stream, context, source, processor, chunks, timer, ticker };
    guessLeft = 0;
    voiceBusy = false;
    micButton.classList.add("recording");
    micButton.setAttribute("aria-pressed", "true");
    guessOn();
    voiceSays("Recording…", false);
  }

  async function stopRecording() {
    if (recording === null) return;
    const { stream, context, source, processor, chunks, timer, ticker } = recording;
    recording = null;
    voiceBusy = true;
    clearTimeout(timer);
    clearInterval(ticker);
    processor.disconnect();
    source.disconnect();
    stream.getTracks().forEach((track) => track.stop());
    const rate = context.sampleRate;
    await context.close();
    micButton.classList.remove("recording");
    micButton.setAttribute("aria-pressed", "false");
    voiceSays("Waiting for the text…", false);
    if (guessing !== null) await guessing;
    const samples = joined(chunks);
    if (samples.length === 0) {
      guessOff();
      voiceBusy = false;
      voiceSays("", false);
      return;
    }
    let wav;
    try {
      wav = await toWav(samples, rate);
    } catch (error) {
      guessOff();
      voiceBusy = false;
      voiceSays("The page could not make the sound: nothing sent.", true);
      return;
    }
    await hearSound(wav);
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

  // The text of the whole sound takes the guess's place, or the line says why not.
  async function hearSound(wav) {
    micButton.disabled = true;
    voiceSays("Waiting for the text…", false);
    try {
      const reply = await post("/hear", wav, { "Content-Type": "audio/wav" });
      const text = (await reply.text()).trim();
      guessOff();
      if (reply.ok) {
        if (text !== "") field.value = field.value === "" ? text : field.value + " " + text;
        voiceSays("", false);
        field.focus();
      } else if (reply.status === 422) {
        voiceSays("Another voice: nothing written.", true);
      } else {
        voiceSays(text, true);
      }
    } catch (error) {
      guessOff();
      voiceSays("The page could not reach the program.", true);
    } finally {
      voiceBusy = false;
      micButton.disabled = false;
    }
  }

  micButton.addEventListener("click", () => {
    if (recording !== null) stopRecording();
    else if (!voiceBusy) startRecording();
  });
}
})();
