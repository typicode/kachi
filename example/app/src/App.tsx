import { useState } from "react";

import {
  Badge,
  Button,
  Card,
  Checkbox,
  Field,
  Form,
  Inline,
  Page,
  PageTitle,
  ProgressBar,
  Select,
  Stack,
  SubmitButton,
  Table,
  TextField,
} from "./design";
import type { BadgeProps } from "./design";

type Priority = "low" | "high";
type Ticket = { id: number; title: string; priority: Priority; done: boolean };

const tone: Record<Priority, BadgeProps["tone"]> = { low: "info", high: "danger" };

export function App() {
  const [tickets, setTickets] = useState<Ticket[]>([
    { id: 1, title: "The invoice shows the wrong total", priority: "high", done: false },
    { id: 2, title: "Add a dark theme", priority: "low", done: true },
  ]);
  const [title, setTitle] = useState("");
  // set when the form is sent with no title, cleared when the title changes
  const [titleError, setTitleError] = useState(false);
  const [priority, setPriority] = useState<Priority>("low");
  const [dark, setDark] = useState(false);

  const done = tickets.filter((ticket) => ticket.done).length;
  const share = tickets.length === 0 ? 0 : Math.round((done / tickets.length) * 100);

  function toggleTheme() {
    document.documentElement.style.colorScheme = dark ? "light" : "dark";
    setDark(!dark);
  }

  function toggle(id: number) {
    setTickets(tickets.map((ticket) => (ticket.id === id ? { ...ticket, done: !ticket.done } : ticket)));
  }

  return (
    <Page>
      <Stack gap="lg">
        <Inline gap="md" justify="between" align="baseline">
          <PageTitle>Tickets</PageTitle>
          <Button kind="ghost" onClick={toggleTheme}>
            {dark ? "Light theme" : "Dark theme"}
          </Button>
        </Inline>

        <Card
          header={{ children: "Progress" }}
          bodies={[
            { children: <ProgressBar progress={share} aria-valuenow={share} aria-label="Tickets done" /> },
            { children: `${done} of ${tickets.length} done` },
          ]}
        />

        <Table
          head={{ row: { cells: [{ children: "Done" }, { children: "Ticket" }, { children: "Priority" }] } }}
          body={{
            rows: tickets.map((ticket) => ({
              key: ticket.id,
              cells: [
                { children: <Checkbox checked={ticket.done} onChange={() => toggle(ticket.id)} /> },
                { children: ticket.title },
                { children: <Badge tone={tone[ticket.priority]}>{ticket.priority}</Badge> },
              ],
            })),
          }}
        />

        <Form
          onSubmit={(event) => {
            event.preventDefault();
            if (title.trim() === "") {
              setTitleError(true);
              return;
            }
            setTickets([...tickets, { id: Date.now(), title, priority, done: false }]);
            setTitle("");
          }}
        >
          <Field
            label={{ children: "Title" }}
            control={{
              children: (
                <TextField
                  value={title}
                  placeholder="What is wrong?"
                  aria-invalid={titleError}
                  onChange={(event) => {
                    setTitle(event.currentTarget.value);
                    setTitleError(false);
                  }}
                />
              ),
            }}
            {...(titleError && { error: { children: "Write a title for the ticket." } })}
          />
          <Field
            label={{ children: "Priority" }}
            control={{
              children: (
                <Select
                  value={priority}
                  onChange={(event) => setPriority(event.currentTarget.value as Priority)}
                  options={[
                    { value: "low", children: "Low" },
                    { value: "high", children: "High" },
                  ]}
                />
              ),
            }}
          />
          <SubmitButton>Add the ticket</SubmitButton>
        </Form>
      </Stack>
    </Page>
  );
}
