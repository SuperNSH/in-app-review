import { mount, Text, View } from "nsh";
import { asInAppReviewError, InAppReview, rustBackend } from "nsh-in-app-review";

async function outcome(answer: Promise<unknown>): Promise<string> {
  try {
    return String(await answer);
  } catch (error) {
    return asInAppReviewError(error).code;
  }
}

function report(name: string, value: string) {
  console.log(`E2E ${name}=${value}`);
}

async function run() {
  report("available", await outcome(new InAppReview().isAvailable()));
  const ids = { appStoreId: "1234567890", microsoftStoreId: "9NBLGGH4R315" };
  report("listing", await outcome(rustBackend().storeListingUrl(ids)));
  for (const request of ["request1", "request2", "request3", "request4"]) {
    report(request, await outcome(new InAppReview().requestReview()));
  }
  report("done", "true");
}

function App() {
  return (
    <View class="flex-1 p-4">
      <Text testID="title" class="text-foreground">nsh-in-app-review on a real host</Text>
    </View>
  );
}

mount(App);
setTimeout(() => void run(), 3000);
