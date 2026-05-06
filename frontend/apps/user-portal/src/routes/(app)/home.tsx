import { createFileRoute, useNavigate } from "@tanstack/react-router";
import { Button } from "@workspace/ui/components/button";
import { Card, CardContent } from "@workspace/ui/components/card";
import { useLogout } from "@/hooks/auth/use-logout";
import { useWalletBalance } from "@/hooks/wallet/use-wallet";

export const Route = createFileRoute("/(app)/home")({
  component: RouteComponent,
});

function RouteComponent() {
  const logout = useLogout();
  const navigate = useNavigate();
  const { data: balance } = useWalletBalance();

  return (
    <div className="flex min-h-svh w-full items-center justify-center p-6 md:p-10">
      <div className="w-full max-w-sm">
        <div className="flex flex-col gap-6">
          <Card>
            {/* <CardHeader> */}
            {/*   <CardTitle>Top Up</CardTitle> */}
            {/*   <CardDescription>Top up now</CardDescription> */}
            {/* </CardHeader> */}
            <CardContent>
              <p>Balance: {balance?.available_balance}</p>
              <p>Pending Balance: {balance?.pending_balance}</p>
              <Button variant="destructive" onClick={() => logout.mutate()}>
                Logout
              </Button>
              <Button onClick={() => navigate({ to: "/transfer" })}>
                Transfer
              </Button>
              <Button onClick={() => navigate({ to: "/top-up" })}>
                Top Up
              </Button>
            </CardContent>
          </Card>
        </div>
      </div>
    </div>
  );
}
