// From Bevy's web template: browsers create audio contexts suspended until the
// page receives a user gesture, so resume every context on the first input.
// See https://developer.chrome.com/blog/web-audio-autoplay/#moving-forward
(function () {
  const audioContextList = [];
  const userInputEventNames = [
    "click",
    "contextmenu",
    "auxclick",
    "dblclick",
    "mousedown",
    "mouseup",
    "pointerup",
    "touchend",
    "keydown",
    "keyup",
  ];
  self.AudioContext = new Proxy(self.AudioContext, {
    construct(target, args) {
      const result = new target(...args);
      audioContextList.push(result);
      return result;
    },
  });
  function resumeAllContexts() {
    let count = 0;
    audioContextList.forEach((context) => {
      if (context.state !== "running") {
        context.resume();
      } else {
        count++;
      }
    });
    if (count > 0 && count === audioContextList.length) {
      userInputEventNames.forEach((name) =>
        document.removeEventListener(name, resumeAllContexts),
      );
    }
  }
  userInputEventNames.forEach((name) =>
    document.addEventListener(name, resumeAllContexts),
  );
})();
