// Example TSX consumer verifying `import { ... } from "heroui-nsh"` across batches 1–6.
import { mount, signal, View } from "nsh";
import {
  Alert,
  Avatar,
  Badge,
  Button,
  Calendar,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  Checkbox,
  Chip,
  ColorSwatch,
  HeroUI,
  ProgressBar,
  Separator,
  Switch,
  Tab,
  TabList,
  Tabs,
  Toaster,
} from "heroui-nsh";

function App() {
  const count = signal(0);
  const agreed = signal(true);
  const sync = signal(false);
  const activeTab = signal(0);

  return (
    <View class="flex-1 gap-4 p-6">
      <Card>
        <CardHeader>
          <CardTitle text="HeroUI v3.2.9 · TSX Consumer" />
        </CardHeader>
        <CardContent>
          <Alert title="Dual Rust + TSX" description="Rendered from the same Rust native module." status="info" />
          <Separator />
          <View class="flex-row items-center gap-3">
            <Avatar name="Hero UI" color="accent" variant="soft" />
            <Badge label="73/73" color="success" variant="soft" />
            <Chip label={`Clicks: ${count()}`} color="accent" variant="soft" />
            <ColorSwatch color="#0485f7" size={28} />
          </View>
          <ProgressBar label="Parity" value={100} color="success" />
          <Tabs>
            <TabList>
              <Tab label="Overview" selected={activeTab() === 0} onPress={() => activeTab.set(0)} />
              <Tab label="Controls" selected={activeTab() === 1} onPress={() => activeTab.set(1)} />
            </TabList>
          </Tabs>
          <Checkbox label="Accept terms" selected={agreed()} onChange={(e) => agreed.set(e.selected)} />
          <Switch label="Sync appearance" selected={sync()} onChange={(e) => sync.set(e.selected)} />
          <Calendar year={2026} month={4} value="2026-04-15" />
          <View class="flex-row gap-2">
            <Button label="Increment" variant="primary" onPress={() => count.set(count() + 1)} />
            <Button label="Toggle Theme" variant="secondary" onPress={() => HeroUI.toggleMode()} />
          </View>
        </CardContent>
      </Card>
      <Toaster />
    </View>
  );
}

mount(() => <App />);
