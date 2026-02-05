const PORT = 3042;

const QUEUE_DELAY = 50;
const CONNECT_DELAY = 500;

function init () {
  const outQueue = [];
  const inQueue = [];

  var socket = null;
  var isConnected = false;

  function dropConnection() {
    socket = null;
    isConnected = false;
  }

  function connect() {
    if (socket !== null) {
      return;
    }

    try {
      socket = new WebSocket(`ws://localhost:${PORT}`);
    } catch (err) {
      console.warn("[GMP] Failed to connect to WebSocket server:", err);
      dropConnection();
      return;
    }

    try {
      setupWebSocket(socket);
    } catch (err) {
      console.warn("[GMP] Failed to initialize WebSocket connection:", err);
      dropConnection();
    }
  }

  function setupWebSocket() {
    if (socket === null) {
      throw new Error("WebSocket is not available.");
    }

    // Socket opened
    socket.addEventListener("open", (event) => {
      console.log("[GMP] Connected to WebSocket server:", event);
      socket.send(JSON.stringify({
        action: "greeting",
        id: chrome.runtime.id,
        version: chrome.runtime.getVersion(),
      }));
      
      isConnected = true;
      keepAlive();
    });

    // Socket error
    socket.addEventListener("error", (event) => {
      event.preventDefault();
      event.stopPropagation();
      event.stopImmediatePropagation();

      socket.close();
      dropConnection();
      console.warn("[GMP] WebSocket error:", event);
    });

    // Socket closed
    socket.addEventListener("close", (event) => {
      event.preventDefault();
      event.stopPropagation();
      event.stopImmediatePropagation();

      dropConnection();
      console.warn("[GMP] WebSocket closed:", event);
    });

    // Message received
    socket.addEventListener("message", (event) => {
      console.log("[GMP] Received message via WebSocket:", event);
      try {
        inQueue.push(JSON.parse(event.data));
      } catch (err) {
        console.warn("Failed to parse incoming message data:", err);
      }
    });
  }

  function keepAlive() {
    let handler = setInterval(() => {
      if (socket === null || !isConnected) {
        clearInterval(handler);
        return;
      }

      socket.send(JSON.stringify({action: "heartbeat"}));
    }, 10 * 1000);
  }

  function handleInput() {
    while (inQueue.length > 0) {
      const msg = inQueue.pop();
      console.log("[GMP] Handling received message:", msg);
    }
  }

  function handleOutput() {
    while (outQueue.length > 0) {
      if (socket === null || !isConnected) {
        return;
      }

      const msg = outQueue.pop();
      socket.send(msg);

      console.log("[GMP] Sent outgoing message:", msg);
    }
  }

  function sendData(data) {
    outQueue.push(JSON.stringify(data));
  }

  connect();
  setInterval(connect, CONNECT_DELAY);

  setInterval(handleInput, QUEUE_DELAY);
  setInterval(handleOutput, QUEUE_DELAY);

  return sendData;
};

const send = init();

// Runs when extension starts
chrome.runtime.onInstalled.addListener(() => {
  console.log('GMP extension installed!');
});
  
// Track tab changes and store data
chrome.tabs.onUpdated.addListener((tabId, changeInfo, tab) => {
  if (changeInfo.status === 'complete' && tab.url) {
    chrome.storage.local.set({
      [`visit_${Date.now()}`]: { 
        url: tab.url, 
        title: tab.title,
        timestamp: Date.now() 
      }
    });
  }
});

// Listen for messages from React popup
chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
  if (request.action === "getVisitHistory") {
    chrome.storage.local.get(null, (data) => {
      const visits = Object.entries(data)
        .filter(([key]) => key.startsWith('visit_'))
        .map(([key, value]) => value)
        .sort((a, b) => b.timestamp - a.timestamp)
        .slice(0, 10); // Last 10 visits
      
      sendResponse({ visits });
    });
  }

  if (request.action === "registerMeet") {
      console.log("[GMP] Register meet:", request);
      
      send({
        action: "register",
        meetId: request.meetId,
      });

      sendResponse({ ok: true });
  }
});
