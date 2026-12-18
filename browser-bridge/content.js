browser.runtime.sendMessage({
    type: "YUKI_PING"
}).then((response) => {
    console.log("Ответ расширения:", response);
}).catch(console.error);

browser.runtime.sendMessage({
    type: "YUKI_MESSAGE",
    text: "Привет, Юки! Это первое сообщение."
}).then((response) => {
    console.log("Ответ Юки на сообщение:", response);
}).catch(console.error);
