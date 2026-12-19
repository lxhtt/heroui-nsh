// Example TSX consumer using the exact same Rust `heroui-nsh` nshm components.
import { mount, signal, View } from "nsh";
import { Button, Card, CardHeader, CardTitle, Chip, HeroUI, Separator } from "heroui-nsh";

function App() {
  const count = signal(0);
  return (
    <View class="flex-1 gap-4 p-6">
      <Card>
        <CardHeader>
          <CardTitle text="HeroUI v3 · TSX Consumer" />
        </CardHeader>
        <Separator />
        <Chip label={`Clicks: ${count()}`} color="accent" variant="soft" />
        <Button label="Increment" variant="primary" onPress={() => count.set(count() + 1)} />
        <Button label="Toggle Theme" variant="secondary" onPress={() => HeroUI.toggleMode()} />
      </Card>
    </View>
  );
}

mount(() => <App />);
