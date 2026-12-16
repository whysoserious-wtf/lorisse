// The voice: one touch records, the next stops; the sound goes to /hear as a
// WAV of 16 kHz, one channel, 16 bits; the text comes back into the field, never sent.
// While it records, the sound so far goes to the same /hear now and then, and
// its text is shown after the field's own as a guess, which the stop replaces.
const micButton = document.getElementById("mic");
const voiceLine = document.getElementById("voice-line");
const MOST_MILLISECONDS = 60000;
const GUESS_EVERY_MILLISECONDS = 1500;
const GUESS_LEAST_SECONDS = 1;
let recording = null;
let voiceBusy = false;
let guessing = null;
let guessLeft = 0;
const heardLine = document.createElement("div");
heardLine.id = "heard";
heardLine.setAttribute("aria-live", "polite");
heardLine.hidden = true;
field.after(heardLine);

function voiceSays(text, failed) {
  voiceLine.textContent = text;
  voiceLine.className = failed ? "failed" : "";
  voiceLine.hidden = text === "";
}

// The field's own text, then the guess in its lighter tone; both as text.
function showGuess(guess) {
  const own = document.createElement("span");
  own.textContent = field.value;
  const guessed = document.createElement("span");
  guessed.className = "guess";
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
