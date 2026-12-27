---
title: Rate button
summary: A button that asks for a review and shows what happened.
---

## The screen

This screen checks availability once and asks for a review when pressed. It offers no button where there is no review flow.

```tsx
import { signal, Text, View } from "nsh";
import { asInAppReviewError, InAppReview } from "nsh-in-app-review";

const review = new InAppReview();
const available = signal(false);
const status = signal("");

review.isAvailable().then(
  (answer) => available.set(answer),
  (error: unknown) => status.set(asInAppReviewError(error).code),
);

function ask() {
  review.requestReview().then(
    (handedOver) => status.set(handedOver ? "Thanks" : "Already asked recently"),
    (error: unknown) => status.set(asInAppReviewError(error).code),
  );
}

export function RateScreen() {
  return (
    <View class="flex-1 gap-3 p-4">
      {available() ? <Text role="button" onPress={ask}>Rate this app</Text> : <Text>No review prompt here</Text>}
      <Text>{status()}</Text>
    </View>
  );
}
```

A larger example with a scripted backend is in the [example app](https://github.com/SuperNSH/in-app-review/blob/master/examples/tsx-app/App.tsx).
