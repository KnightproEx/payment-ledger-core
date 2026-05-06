import { type AnyFieldApi, useForm } from "@tanstack/react-form";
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
  FieldGroup,
  FieldLabel,
} from "@workspace/ui/components/field";
import { Input } from "@workspace/ui/components/input";

function FieldInfo({ field }: { field: AnyFieldApi }) {
  return (
    <>
      {field.state.meta.isTouched && !field.state.meta.isValid ? (
        <em>{field.state.meta.errors.join(",")}</em>
      ) : null}
      {field.state.meta.isValidating ? "Validating..." : null}
    </>
  );
}

export const Route = createFileRoute("/(auth)/register")({
  component: RouteComponent,
});

function RouteComponent() {
  const form = useForm({
    defaultValues: {
      username: "",
      email: "",
      password: "",
      confirmPassword: "",
    },
    onSubmit: async ({ value }) => {
      // Do something with form data
      console.log(value);
    },
  });

  return (
    <div className="flex min-h-svh w-full items-center justify-center p-6 md:p-10">
      <div className="w-full max-w-sm">
        <Card>
          <CardHeader>
            <CardTitle>Create an account</CardTitle>
            <CardDescription>
              Enter your information below to create your account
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
                  <form.Field
                    name="username"
                    validators={{
                      onChange: ({ value }) =>
                        !value
                          ? "Required"
                          : value.length < 3
                            ? "Must be at least 3 characters"
                            : undefined,
                      onChangeAsyncDebounceMs: 500,
                      onChangeAsync: async ({ value }) => {
                        await new Promise((resolve) =>
                          setTimeout(resolve, 1000),
                        );
                        return value.includes("error") && 'No "error" allowed';
                      },
                    }}
                    children={(field) => {
                      return (
                        <>
                          <FieldLabel htmlFor="username">Username</FieldLabel>
                          <Input
                            id={field.name}
                            name={field.name}
                            value={field.state.value}
                            onBlur={field.handleBlur}
                            onChange={(e) => field.handleChange(e.target.value)}
                          />
                          <FieldInfo field={field} />
                        </>
                      );
                    }}
                  />
                </Field>
                <Field>
                  <form.Field
                    name="email"
                    validators={{
                      onChange: ({ value }) =>
                        !value
                          ? "Required"
                          : value.length < 3
                            ? "Must be at least 3 characters"
                            : undefined,
                      onChangeAsyncDebounceMs: 500,
                      onChangeAsync: async ({ value }) => {
                        await new Promise((resolve) =>
                          setTimeout(resolve, 1000),
                        );
                        return value.includes("error") && 'No "error" allowed';
                      },
                    }}
                    children={(field) => {
                      return (
                        <>
                          <FieldLabel htmlFor="email">Email</FieldLabel>
                          <Input
                            id={field.name}
                            name={field.name}
                            value={field.state.value}
                            onBlur={field.handleBlur}
                            onChange={(e) => field.handleChange(e.target.value)}
                          />
                          <FieldInfo field={field} />
                          <FieldDescription>
                            We&apos;ll use this to contact you. We will not
                            share your email with anyone else.
                          </FieldDescription>
                        </>
                      );
                    }}
                  />
                </Field>
                <Field>
                  <form.Field
                    name="password"
                    validators={{
                      onChange: ({ value }) =>
                        !value ? "Required" : undefined,
                      onChangeAsyncDebounceMs: 500,
                      onChangeAsync: async ({ value }) => {
                        await new Promise((resolve) =>
                          setTimeout(resolve, 1000),
                        );
                        return value.includes("error") && 'No "error" allowed';
                      },
                    }}
                    children={(field) => {
                      return (
                        <>
                          <div className="flex items-center">
                            <FieldLabel htmlFor="password">Password</FieldLabel>
                          </div>
                          <Input
                            id={field.name}
                            name={field.name}
                            value={field.state.value}
                            onBlur={field.handleBlur}
                            onChange={(e) => field.handleChange(e.target.value)}
                          />
                          <FieldInfo field={field} />
                          <FieldDescription>
                            Must be at least 8 characters long.
                          </FieldDescription>
                        </>
                      );
                    }}
                  />
                </Field>
                <Field>
                  <form.Field
                    name="confirmPassword"
                    validators={{
                      onChange: ({ value }) =>
                        !value ? "Required" : undefined,
                      onChangeAsyncDebounceMs: 500,
                      onChangeAsync: async ({ value }) => {
                        await new Promise((resolve) =>
                          setTimeout(resolve, 1000),
                        );
                        return value.includes("error") && 'No "error" allowed';
                      },
                    }}
                    children={(field) => {
                      return (
                        <>
                          <div className="flex items-center">
                            <FieldLabel htmlFor="confirmPassword">
                              Confirm Password
                            </FieldLabel>
                          </div>
                          <Input
                            id={field.name}
                            name={field.name}
                            value={field.state.value}
                            onBlur={field.handleBlur}
                            onChange={(e) => field.handleChange(e.target.value)}
                          />
                          <FieldInfo field={field} />
                          <FieldDescription>
                            Please confirm your password.
                          </FieldDescription>
                        </>
                      );
                    }}
                  />
                </Field>
                <FieldGroup>
                  <Field>
                    <form.Subscribe
                      selector={(state) => [
                        state.canSubmit,
                        state.isSubmitting,
                      ]}
                      children={([canSubmit, isSubmitting]) => (
                        <>
                          <Button type="submit" disabled={!canSubmit}>
                            {isSubmitting ? "..." : "Create Account"}
                          </Button>
                          <FieldDescription className="px-6 text-center">
                            Already have an account?{" "}
                            <a href="/login">Sign in</a>
                          </FieldDescription>
                        </>
                      )}
                    />
                  </Field>
                </FieldGroup>
              </FieldGroup>
            </form>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
