browser.runtime.onMessage.addListener((message) => {
    if (message.type === "YUKI_PING") {
        return browser.runtime.sendNativeMessage(
            "yuki_bridge",
            { type: "ping" }
        );
    }

    if (message.type === "YUKI_MESSAGE") {
        return browser.runtime.sendNativeMessage(
            "yuki_bridge",
            {
                type: "message",
                text: message.text
            }
        );
    }
});

