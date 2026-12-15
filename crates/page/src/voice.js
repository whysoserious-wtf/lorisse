// The voice: one touch records, the next stops; the sound goes to /hear as a
// WAV of 16 kHz, one channel, 16 bits; the text comes back into the field, never sent.
const micButton = document.getElementById("mic");
const voiceLine = document.getElementById("voice-line");
const MOST_MILLISECONDS = 60000;
let recording = null;
let voiceBusy = false;

function voiceSays(text, failed) {
  voiceLine.textContent = text;
  voiceLine.className = failed ? "failed" : "";
  voiceLine.hidden = text === "";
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
  recording = { stream, context, source, processor, chunks, timer };
  voiceBusy = false;
  micButton.classList.add("recording");
  micButton.setAttribute("aria-pressed", "true");
  voiceSays("Recording…", false);
}

async function stopRecording() {
  if (recording === null) return;
  const { stream, context, source, processor, chunks, timer } = recording;
  recording = null;
  voiceBusy = true;
  clearTimeout(timer);
  processor.disconnect();
  source.disconnect();
  stream.getTracks().forEach((track) => track.stop());
  const rate = context.sampleRate;
  await context.close();
  micButton.classList.remove("recording");
  micButton.setAttribute("aria-pressed", "false");
  const length = chunks.reduce((sum, chunk) => sum + chunk.length, 0);
  if (length === 0) {
    voiceBusy = false;
    voiceSays("", false);
    return;
  }
  const samples = new Float32Array(length);
  let at = 0;
  for (const chunk of chunks) {
    samples.set(chunk, at);
    at += chunk.length;
  }
  let wav;
  try {
    wav = await toWav(samples, rate);
  } catch (error) {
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

async function hearSound(wav) {
  micButton.disabled = true;
  voiceSays("Waiting for the text…", false);
  try {
    const reply = await post("/hear", wav, { "Content-Type": "audio/wav" });
    const text = (await reply.text()).trim();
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
