import { signal, Text, View } from "nsh";
import { asInAppReviewError, InAppReview } from "nsh-in-app-review";

const review = new InAppReview();
const status = signal("not asked");

export function RateButton() {
  const ask = () => {
    review.requestReview().then(
      (handedOver) => status.set(handedOver ? "handed to the OS" : "quota used up"),
      (error: unknown) => status.set(asInAppReviewError(error).code),
    );
  };

  return (
    <View class="flex-1 gap-3 p-4">
      <Text>{status()}</Text>
      <Text role="button" onPress={ask}>Rate this app</Text>
    </View>
  );
}
