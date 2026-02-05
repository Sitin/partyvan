// This runs on every webpage
console.log('Content script loaded on:', window.location.href);

function getIsGoogleMeet() {
  return window.location.href.startsWith("https://meet.google.com/");
};

function getGoogleMeetId() {
  if (!getIsGoogleMeet) {
    return undefined;
  }
  return window.location.href
    .replace(/^https:\/\/meet\.google\.com\//, "") // Remove base URL
    .replace(/\?.*$/, "") // Remove URL parameters
    .replace(/#.*$/, "") // Remove anchors
    .replace(/\/$/, "") // Remove trailing slash;
}

function getMicButtonElement() {
  if (!getIsGoogleMeet()) {
    return;
  }

  const candidates = document.querySelectorAll('[data-is-muted]');
    // Not an active Google Meet with microphone button
    if (candidates.length !== 2) {
      return;
    }
    return element = candidates[0];
}

function getIsMuted() {
  const toggleButton = getMicButtonElement();

  if (!toggleButton) {
    return;
  }

  let value = toggleButton.getAttribute("data-is-muted");

  console.log('[GMP] Mute attribute value is:', value);

  if (value === undefined || value === null) {
    return;
  }

  if (value === "true" || value === true) {
    return true;
  }

  return false;
}

// Listen for messages from your React popup
chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
  // Get page info
  if (request.action === "getPageInfo") {
    console.log('[GMP] Received "getPageInfo" request.');

    sendResponse({
      title: document.title,
      url: window.location.href,
      isGoogleMeet: getIsGoogleMeet(),
      meetId: getGoogleMeetId(),
      isMuted: getIsMuted(),
    });
  }

  // Toggle mute
  if (request.action === "toggleMute") {
    console.log('[GMP] Received "toggleMute" request.');

    // Not a Google Meet
    if (!getIsGoogleMeet()) {
      console.error('[GMP] Attempt to toggle mute for not Google Meet page.');
      sendResponse({
        "isMuted": undefined,
      });
      return;
    }

    // Debug Google Meet ID
    const meetId = getGoogleMeetId();
    console.log(`[GMP] Google Meet ID: ${meetId}`);

    // Get button
    const toggleButton = getMicButtonElement();

    // Not an active Google Meet with microphone button
    if (toggleButton === undefined) {
      console.error("[GMP] Can't find the mute toggle.");
      sendResponse({
        "isMuted": undefined,
      });
      return;
    }

    // Retrieve state
    const isMutedState = getIsMuted();
    console.log(`[GMP] Current muted state: ${isMutedState}`);

    // Toggle mute
    element.click();
    const isMuted = !isMutedState;

    console.log(`[GMP] Mute toggled and set to: ${isMuted}`);
    sendResponse({
      "isMuted": isMuted,
    });
  }
});
