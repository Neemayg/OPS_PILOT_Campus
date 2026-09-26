chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: "opspilot-lookup-asset",
    title: 'Lookup Asset: "%s"',
    contexts: ["selection"]
  });
  
  chrome.contextMenus.create({
    id: "opspilot-report-incident",
    title: 'Report Incident for: "%s"',
    contexts: ["selection"]
  });
});

chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId === "opspilot-lookup-asset") {
    // Open OpsPilot Asset Memory Page
    const assetId = encodeURIComponent(info.selectionText.trim().replace(/\s+/g, '-'));
    const opsPilotUrl = `http://localhost:3000/app/assets/${assetId}`;
    chrome.tabs.create({ url: opsPilotUrl });
  }
  
  if (info.menuItemId === "opspilot-report-incident") {
    // Open OpsPilot Incident Report Page
    // Since the PWA doesn't accept query params natively without modification,
    // we just navigate to the report page and the user can paste.
    // (Ideally, the frontend would read ?signal= from the URL)
    const signal = encodeURIComponent(info.selectionText.trim());
    const opsPilotUrl = `http://localhost:3000/app/incidents/report?signal=${signal}`;
    chrome.tabs.create({ url: opsPilotUrl });
  }
});
