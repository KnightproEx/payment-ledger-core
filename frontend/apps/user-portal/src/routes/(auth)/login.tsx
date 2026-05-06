import type { AnyFieldApi } from "@tanstack/react-form";
import { useForm } from "@tanstack/react-form";
import { createFileRoute } from "@tanstack/react-router";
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
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
} from "@workspace/ui/components/field";
import { Input } from "@workspace/ui/components/input";
import { z } from "zod";
import { useLogin } from "@/hooks/auth/use-login";

export const Route = createFileRoute("/(auth)/login")({
  component: RouteComponent,
});

function FieldInfo({ field }: { field: AnyFieldApi }) {
  const isInvalid = field.state.meta.isTouched && !field.state.meta.isValid;
  return <>{isInvalid && <FieldError errors={field.state.meta.errors} />}</>;
}

const formSchema = z.object({
  email: z.string().min(1, "Required"),
  password: z.string().min(1, "Required"),
});

function RouteComponent() {
  const login = useLogin();
  const form = useForm({
    validators: {
      onSubmit: formSchema,
    },
    defaultValues: {
      email: "",
      password: "",
    },
    onSubmit: async ({ value }) => {
      login.mutate(value);
    },
  });

  return (
    <div className="flex min-h-svh w-full items-center justify-center p-6 md:p-10">
      <div className="w-full max-w-sm">
        <div className="flex flex-col gap-6">
          <Card>
            <CardHeader>
              <CardTitle>Login to your account</CardTitle>
              <CardDescription>
                Enter your email below to login to your account
              </CardDescription>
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
                    <form.Field name="email">
                      {(field) => {
                        return (
                          <>
                            <FieldLabel htmlFor="email">Email</FieldLabel>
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
                    <form.Field name="password">
                      {(field) => (
                        <>
                          <div className="flex items-center">
                            <FieldLabel htmlFor="password">Password</FieldLabel>
                            {/* TODO: */}
                            {/* <a */}
                            {/*   href="#" */}
                            {/*   className="ml-auto inline-block text-sm underline-offset-4 hover:underline" */}
                            {/* > */}
                            {/*   Forgot your password? */}
                            {/* </a> */}
                          </div>
                          <Input
                            id={field.name}
                            name={field.name}
                            value={field.state.value}
                            onBlur={field.handleBlur}
                            onChange={(e) => field.handleChange(e.target.value)}
                          />
                          <FieldInfo field={field} />
                        </>
                      )}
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
                        <Button type="submit" disabled={!canSubmit}>
                          {isSubmitting ? "..." : "Login"}
                        </Button>
                      )}
                    </form.Subscribe>
                    <FieldDescription className="text-center">
                      Don&apos;t have an account?{" "}
                      <a href="/register">Sign up</a>
                    </FieldDescription>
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
