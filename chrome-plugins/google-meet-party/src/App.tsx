import './App.css';
import { useEffect, useState } from 'react';

function App() {
  const [pageInfo, setPageInfo] = useState<any>(null);
  const [isGoogleMeet, setIsGoogleMeet] = useState<boolean | undefined>(undefined);
  const [googleMeetId, setGoogleMeetId] = useState<string | undefined>(undefined);
  const [isMuted, setIsMuted] = useState<boolean | undefined>(undefined);
  const [name, setName] = useState<string | undefined>(undefined);
  
  // Request page information
  const requestPageInfo = () => {
    chrome.tabs.query({active: true, currentWindow: true}, (tabs) => {
      const tabId = tabs[0].id;
      if (tabId === undefined) {
        return;
      };

      chrome.tabs.sendMessage(tabId, {action: "getPageInfo"}, (response) => {
        console.log('[GMP] Response from "getPageInfo" handler:', response);
        setPageInfo({
          title: response.title,
          url: response.url,
        });
        setGoogleMeetId(response.meetId);
        setIsMuted(response.isMuted);
        setIsGoogleMeet(response.isGoogleMeet);
      });
    });
  };

  // Toggle mute button
  const toggleMute = () => {
    chrome.tabs.query({active: true, currentWindow: true}, (tabs) => {
      const tabId = tabs[0].id;
      if (tabId === undefined) {
        return;
      };

      chrome.tabs.sendMessage(tabId, {action: "toggleMute"}, (response) => {
        console.log(`[GMP] Response from "toggleMute" handler: ${response}`);
        setIsMuted(response.isMuted);
      });
    });
  };

  // Register meet
  const registerMeet = () => {
    chrome.runtime.sendMessage({
      action: "registerMeet",
      name: name,
      meetId: googleMeetId,
    }, (response) => {
      console.log("[GMP] Register meet response:", response);
    });
  }

  // Retrieve page info on start
  useEffect(() => {
    requestPageInfo();
  }, []);

  // Template
  return (
    <div style={{ padding: '20px', minWidth: '300px' }}>
      <h1>Google Meet Party</h1>
      {isGoogleMeet && (
        <div>
          <div>
            <button onClick={toggleMute} style={{ margin: '5px' }}>
              {isMuted ? "🔇" : "🔊"}
            </button>
          </div>
          <div>
            <input type='text' value={name || googleMeetId} style={{ width: '50px' }} onChange={(event) => {
              setName(event.target.value);
            }}></input>
            <button onClick={registerMeet} style={{ margin: '5px' }}>
              ✅
            </button>
          </div>
        </div>
      )}
      {pageInfo && (
        <div style={{ marginTop: '10px', padding: '10px' }}>
          {isGoogleMeet && (
            <p><strong>Google Meet ID:</strong> {googleMeetId}</p>
          )}
        </div>
      )}
    </div>
  );
}

export default App
