import { type AnyFieldApi, useForm } from "@tanstack/react-form";
import { createFileRoute, useNavigate } from "@tanstack/react-router";
import { Button } from "@workspace/ui/components/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@workspace/ui/components/card";
import {
  Field,
  FieldError,
  FieldGroup,
  FieldLabel,
} from "@workspace/ui/components/field";
import { Input } from "@workspace/ui/components/input";
import { v4 as uuid } from "uuid";
import z from "zod";
import { useTransfer } from "@/hooks/transaction/use-transfer";

export const Route = createFileRoute("/(app)/transfer")({
  component: RouteComponent,
});

function FieldInfo({ field }: { field: AnyFieldApi }) {
  const isInvalid = field.state.meta.isTouched && !field.state.meta.isValid;
  return <>{isInvalid && <FieldError errors={field.state.meta.errors} />}</>;
}

const formSchema = z.object({
  amount: z.number().gte(1, "Minimum 1.00"),
  destination_phone_no: z.string().min(10, "Invalid phone no"),
  idempotency_key: z.uuidv4(),
  currency_code: z.literal("USD"),
});

function RouteComponent() {
  const transfer = useTransfer();
  const navigate = useNavigate();
  const form = useForm({
    validators: {
      onSubmit: formSchema,
    },
    defaultValues: {
      amount: 0,
      idempotency_key: uuid(),
      currency_code: "USD",
      destination_phone_no: "",
    },
    onSubmit: async ({ value }) => {
      transfer.mutate(value);
    },
  });

  return (
    <div className="flex min-h-svh w-full items-center justify-center p-6 md:p-10">
      <div className="w-full max-w-sm">
        <div className="flex flex-col gap-6">
          <Card>
            <CardHeader>
              <CardTitle>Transfer</CardTitle>
              <CardDescription>P2P Transfer</CardDescription>
            </CardHeader>
            <CardContent>
              <form
                onSubmit={(e) => {
                  e.preventDefault();
                  e.stopPropagation();
                  form.handleSubmit();
                }}
              >
                <FieldGroup>
                  <Field>
                    <form.Field name="amount">
                      {(field) => {
                        return (
                          <>
                            <FieldLabel htmlFor="amount">Amount</FieldLabel>
                            <Input
                              id={field.name}
                              name={field.name}
                              value={field.state.value}
                              onBlur={field.handleBlur}
                              onChange={(e) =>
                                field.handleChange(e.target.valueAsNumber)
                              }
                              type="number"
                            />
                            <FieldInfo field={field} />
                          </>
                        );
                      }}
                    </form.Field>
                  </Field>
                  <Field>
                    <form.Field name="destination_phone_no">
                      {(field) => {
                        return (
                          <>
                            <FieldLabel htmlFor="phone_no">phone no</FieldLabel>
                            <Input
                              id={field.name}
                              name={field.name}
                              value={field.state.value}
                              onBlur={field.handleBlur}
                              onChange={(e) =>
                                field.handleChange(e.target.value)
                              }
                            />
                            <FieldInfo field={field} />
                          </>
                        );
                      }}
                    </form.Field>
                  </Field>
                  <Field>
                    <form.Subscribe
                      selector={(state) => [
                        state.canSubmit,
                        state.isSubmitting,
                      ]}
                    >
                      {([canSubmit, isSubmitting]) => (
                        <>
                          <Button type="submit" disabled={!canSubmit}>
                            {isSubmitting ? "..." : "Transfer"}
                          </Button>
                          <Button
                            variant="outline"
                            disabled={!canSubmit}
                            onClick={() =>
                              navigate({ to: "/home", replace: true })
                            }
                          >
                            Cancel
                          </Button>
                        </>
                      )}
                    </form.Subscribe>
                  </Field>
                </FieldGroup>
              </form>
            </CardContent>
          </Card>
        </div>
      </div>
    </div>
  );
}
