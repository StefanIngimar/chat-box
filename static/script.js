// const ws = new WebSocket('ws://127.0.0.1:8080/ws');
const messages = document.getElementById('messages');
const input = document.getElementById('input');
const room = "general"; // hardcode for now
const ws = new WebSocket(`ws://127.0.0.1:8080/ws/${room}`);
const username = prompt("Your name:") || "anonymous";

ws.onopen = () => {
  ws.send(username); // this becomes the first message the server reads as the username
};

function addMessage(text, isOwn = false) {
  const msg = document.createElement('div');
  msg.textContent = text;
  msg.className = isOwn
    ? 'ml-auto max-w-[75%] rounded-lg bg-indigo-600 px-3 py-2 text-sm text-white'
    : 'mr-auto max-w-[75%] rounded-lg bg-gray-700 px-3 py-2 text-sm text-white';
  messages.appendChild(msg);
  msg.scrollIntoView({ behavior: 'smooth' });
}

let lastSent = [];

input.addEventListener('keypress', (e) => {
  if (e.key === 'Enter' && input.value) {
    addMessage(input.value, true);
    lastSent.push(input.value);
    ws.send(input.value);
    input.value = '';
  }
});

ws.onmessage = (event) => {
  const idx = lastSent.indexOf(event.data);
  if (idx !== -1) {
    lastSent.splice(idx, 1);
  } else {
    addMessage(event.data, false);
  }
};
