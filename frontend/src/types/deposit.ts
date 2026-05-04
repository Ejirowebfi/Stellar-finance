import { z } from "zod";

export const depositSchema = z.object({
  amount: z
    .string()
    .min(1, "Amount is required")
    .refine((v) => !isNaN(Number(v)) && Number(v) > 0, {
      message: "Must be a positive number",
    })
    .refine((v) => Number(v) >= 1, {
      message: "Minimum deposit is 1 XLM",
    }),
});

export type DepositFormValues = z.infer<typeof depositSchema>;
