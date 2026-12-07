import { mount, signal, Text, View } from "nsh";
import { asInAppReviewError, fakeOpener, InAppReview, memoryBackend, memoryQuotaTracker } from "nsh-in-app-review";

const backend = memoryBackend();
const opener = fakeOpener();
const review = new InAppReview({ backend, opener, quota: memoryQuotaTracker() });

const availability = signal("checking");
const message = signal("nothing yet");
const listing = signal("no store listing opened");

function codeOf(error: unknown): string {
  return asInAppReviewError(error).code;
}

review.isAvailable().then(
  (available) => availability.set(available ? "review flow available" : "no review flow on this platform"),
  (error: unknown) => availability.set(`availability failed ${codeOf(error)}`),
);

function request() {
  message.set("waiting for the prompt to finish");
  review.requestReview().then(
    (ran) =>
      message.set(
        ran
          ? "the flow ran to its end; the OS may still have shown nothing"
          : "the quota refused; no request was made",
      ),
    (error: unknown) => message.set(codeOf(error)),
  );
}

function finish() {
  message.set(backend.finishPrompt(true) ? "the prompt was finished" : "no prompt is waiting");
}

function openListing() {
  review.openStoreListing({ appStoreId: "1234567890" }).then(
    () => listing.set(opener.lastOpened() ?? "the opener was not called"),
    (error: unknown) => listing.set(codeOf(error)),
  );
}

function App() {
  return (
    <View class="flex-1 gap-3 p-4">
      <Text testID="title" class="text-foreground">nsh-in-app-review</Text>
      <Text testID="availability" class="text-foreground">{availability()}</Text>
      <Text testID="message" class="text-foreground">{message()}</Text>
      <Text testID="listing" class="text-foreground">{listing()}</Text>
      <Text testID="request" role="button" onPress={request} class="rounded-(--radius) bg-muted px-3 py-2">
        Ask for a review (the OS may show nothing)
      </Text>
      <Text testID="finish" role="button" onPress={finish} class="rounded-(--radius) bg-muted px-3 py-2">
        Finish the scripted prompt
      </Text>
      <Text testID="open-listing" role="button" onPress={openListing} class="rounded-(--radius) bg-muted px-3 py-2">
        Open the store listing
      </Text>
    </View>
  );
}

mount(App);
