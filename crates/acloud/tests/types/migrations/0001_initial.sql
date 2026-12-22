CREATE TABLE "event" (
    "tenant" text NOT NULL,
    "id" bigint GENERATED ALWAYS AS IDENTITY,
    "title" text NOT NULL,
    "starts" timestamptz NOT NULL,
    "ends" timestamptz,
    "code" uuid NOT NULL,
    "other" uuid,
    "details" jsonb NOT NULL,
    "extra" jsonb,
    PRIMARY KEY ("tenant", "id")
);
