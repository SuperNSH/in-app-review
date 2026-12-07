import { mount, signal, Text, View } from "nsh";
import { asInAppReviewError, fakeOpener, InAppReview, memoryBackend, memoryQuotaTracker } from "nsh-in-app-review";

const nativeReview = new InAppReview();
const backend = memoryBackend();
const opener = fakeOpener();
const scripted = new InAppReview({ backend, opener, quota: memoryQuotaTracker() });

const available = signal("checking");
const nativeStatus = signal("nothing yet");
const scriptedStatus = signal("nothing yet");
const listing = signal("no store listing opened");

function codeOf(error: unknown): string {
  return asInAppReviewError(error).code;
}

nativeReview.isAvailable().then(
  (answer) => available.set(answer ? "the OS review flow is available" : "this platform has no OS review flow"),
  (error: unknown) => available.set(`availability failed ${codeOf(error)}`),
);

function requestNative() {
  nativeStatus.set("asking the OS");
  nativeReview.requestReview().then(
    (ran) => nativeStatus.set(ran ? "handed to the OS; it may show nothing" : "the quota refused; no request was made"),
    (error: unknown) => nativeStatus.set(codeOf(error)),
  );
}

function requestScripted() {
  scriptedStatus.set("waiting for the prompt to finish");
  scripted.requestReview().then(
    (ran) => scriptedStatus.set(ran ? "the scripted prompt ran to its end" : "the quota refused; no request was made"),
    (error: unknown) => scriptedStatus.set(codeOf(error)),
  );
}

function finishScripted() {
  scriptedStatus.set(backend.finishPrompt(true) ? "the scripted prompt completed" : "no scripted prompt is waiting");
}

function openListing() {
  scripted.openStoreListing({ appStoreId: "1234567890" }).then(
    () => listing.set(opener.lastOpened() ?? "the opener was not called"),
    (error: unknown) => listing.set(codeOf(error)),
  );
}

function App() {
  return (
    <View class="flex-1 gap-4 p-4">
      <Text testID="title" class="text-foreground">nsh-in-app-review demo</Text>

      <View class="gap-2">
        <Text class="text-foreground">This device</Text>
        <Text testID="availability" class="text-muted-foreground">{available()}</Text>
        <Text testID="native-status" class="text-foreground">{nativeStatus()}</Text>
        <Text testID="request-native" role="button" onPress={requestNative} class="rounded-(--radius) bg-muted px-3 py-2">
          Ask the OS for a review
        </Text>
        <Text class="text-muted-foreground">
          The OS may show nothing, and a handover is not proof that it did.
        </Text>
      </View>

      <View class="gap-2">
        <Text class="text-foreground">A scripted backend, so the whole flow is visible everywhere</Text>
        <Text testID="scripted-status" class="text-foreground">{scriptedStatus()}</Text>
        <Text testID="request-scripted" role="button" onPress={requestScripted} class="rounded-(--radius) bg-muted px-3 py-2">
          Request through the scripted backend
        </Text>
        <Text testID="finish-scripted" role="button" onPress={finishScripted} class="rounded-(--radius) bg-muted px-3 py-2">
          Finish the scripted prompt
        </Text>
        <Text testID="listing" class="text-muted-foreground">{listing()}</Text>
        <Text testID="open-listing" role="button" onPress={openListing} class="rounded-(--radius) bg-muted px-3 py-2">
          Open the store listing
        </Text>
      </View>
    </View>
  );
}

mount(App);
