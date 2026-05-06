import { createFileRoute, useNavigate } from "@tanstack/react-router";
import { useMe } from "@/hooks/auth/use-me";

export const Route = createFileRoute("/")({
  component: App,
});

function App() {
  const navigate = useNavigate();
  const { status } = useMe();

  if (status === "success") {
    navigate({ to: "/home" });
  } else if (status === "error") {
    navigate({ to: "/login" });
  }
}
