import { afterEach, expect, test } from "vitest";
import { cleanup, render, screen } from "@testing-library/react";

import { Badge } from "@/components/ui/badge";
import {
  Card,
  CardAction,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuPortal,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import {
  NativeSelect,
  NativeSelectOptGroup,
  NativeSelectOption,
} from "@/components/ui/native-select";
import { Separator } from "@/components/ui/separator";
import {
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from "@/components/ui/sheet";
import {
  Table,
  TableBody,
  TableCaption,
  TableCell,
  TableFooter,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Textarea } from "@/components/ui/textarea";

afterEach(cleanup);

test("card renders every slot and forwards props", () => {
  render(
    <Card data-testid="card" aria-label="card">
      <CardHeader data-testid="header">
        <CardTitle data-testid="title">Title</CardTitle>
        <CardDescription data-testid="description">Description</CardDescription>
        <CardAction data-testid="action">Action</CardAction>
      </CardHeader>
      <CardContent data-testid="content">Content</CardContent>
      <CardFooter data-testid="footer">Footer</CardFooter>
    </Card>,
  );
  for (const slot of [
    "card",
    "header",
    "title",
    "description",
    "action",
    "content",
    "footer",
  ]) {
    const node = screen.getByTestId(slot);
    expect(node.getAttribute("data-slot")).toBe(
      slot === "card" ? "card" : `card-${slot}`,
    );
    expect(node.textContent).toBeTruthy();
  }
  expect(screen.getByTestId("card").getAttribute("aria-label")).toBe("card");
});

test("textarea forwards props to the native control", () => {
  render(<Textarea aria-label="note" placeholder="type here" defaultValue="x" />);
  const area = screen.getByLabelText("note") as HTMLTextAreaElement;
  expect(area.getAttribute("data-slot")).toBe("textarea");
  expect(area.getAttribute("placeholder")).toBe("type here");
  expect(area.value).toBe("x");
});

test("separator covers both default and explicit orientation/decorative", () => {
  const { unmount } = render(<Separator data-testid="s1" />);
  expect(screen.getByTestId("s1").getAttribute("data-slot")).toBe("separator");
  expect(screen.getByTestId("s1").getAttribute("role")).toBe("none");
  unmount();

  render(
    <Separator
      data-testid="s2"
      orientation="vertical"
      decorative={false}
      aria-label="divider"
    />,
  );
  const s2 = screen.getByTestId("s2");
  expect(s2.getAttribute("aria-label")).toBe("divider");
  expect(s2.getAttribute("data-orientation")).toBe("vertical");
});

test("badge renders the default span and the asChild variant", () => {
  const { unmount } = render(<Badge data-testid="b1">One</Badge>);
  const b1 = screen.getByTestId("b1");
  expect(b1.tagName).toBe("SPAN");
  expect(b1.getAttribute("data-variant")).toBe("default");
  unmount();

  render(
    <Badge asChild variant="destructive" data-testid="b2">
      <a href="/two">Two</a>
    </Badge>,
  );
  const b2 = screen.getByTestId("b2");
  expect(b2.tagName).toBe("A");
  expect(b2.getAttribute("data-variant")).toBe("destructive");
  expect(b2.getAttribute("href")).toBe("/two");
});

test("native select renders options and opt groups", () => {
  render(
    <NativeSelect size="sm" aria-label="plan" defaultValue="b">
      <NativeSelectOption value="a">A</NativeSelectOption>
      <NativeSelectOptGroup label="group">
        <NativeSelectOption value="b">B</NativeSelectOption>
      </NativeSelectOptGroup>
    </NativeSelect>,
  );
  const select = screen.getByLabelText("plan") as HTMLSelectElement;
  expect(select.getAttribute("data-size")).toBe("sm");
  expect(select.querySelectorAll("option")).toHaveLength(2);
  expect(select.querySelector("optgroup")?.getAttribute("data-slot")).toBe(
    "native-select-optgroup",
  );
  expect(select.value).toBe("b");
});

test("table renders header, body, footer and caption", () => {
  render(
    <Table>
      <TableHeader data-testid="thead">
        <TableRow>
          <TableHead data-testid="th">Head</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody data-testid="tbody">
        <TableRow data-testid="row">
          <TableCell data-testid="td">Cell</TableCell>
        </TableRow>
      </TableBody>
      <TableFooter data-testid="tfoot">
        <TableRow>
          <TableCell>Total</TableCell>
        </TableRow>
      </TableFooter>
      <TableCaption data-testid="caption">Caption</TableCaption>
    </Table>,
  );
  expect(screen.getByTestId("thead").getAttribute("data-slot")).toBe(
    "table-header",
  );
  expect(screen.getByTestId("tbody").getAttribute("data-slot")).toBe(
    "table-body",
  );
  expect(screen.getByTestId("tfoot").getAttribute("data-slot")).toBe(
    "table-footer",
  );
  expect(screen.getByTestId("caption").getAttribute("data-slot")).toBe(
    "table-caption",
  );
  expect(screen.getByTestId("th").tagName).toBe("TH");
  expect(screen.getByTestId("td").tagName).toBe("TD");
  expect(screen.getByTestId("row").tagName).toBe("TR");
});

test("dialog renders trigger, close button and footer close button", () => {
  render(
    <Dialog open>
      <DialogTrigger data-testid="trigger">Open</DialogTrigger>
      <DialogContent data-testid="content" showCloseButton>
        <DialogHeader>
          <DialogTitle>Title</DialogTitle>
          <DialogDescription>Description</DialogDescription>
        </DialogHeader>
        Body
        <DialogFooter showCloseButton>
          <DialogClose data-testid="inline-close">Cancel</DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>,
  );
  expect(screen.getByTestId("trigger").getAttribute("data-slot")).toBe(
    "dialog-trigger",
  );
  expect(screen.getByTestId("content").getAttribute("data-slot")).toBe(
    "dialog-content",
  );
  expect(screen.getByTestId("inline-close").getAttribute("data-slot")).toBe(
    "dialog-close",
  );
  expect(
    screen.getAllByRole("button", { name: /close/i }).length,
  ).toBeGreaterThan(0);
});

test("dialog footer renders without its optional close button", () => {
  render(
    <Dialog open>
      <DialogContent showCloseButton={false}>
        <DialogFooter data-testid="footer">
          <DialogClose data-testid="cancel">Cancel</DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>,
  );
  expect(screen.getByTestId("footer").getAttribute("data-slot")).toBe(
    "dialog-footer",
  );
  expect(screen.getByTestId("cancel").getAttribute("data-slot")).toBe(
    "dialog-close",
  );
});

test("sheet renders every side plus header, footer and close", () => {
  for (const side of ["right", "left", "top", "bottom"] as const) {
    cleanup();
    render(
      <Sheet open>
        <SheetTrigger data-testid={`trigger-${side}`}>Open</SheetTrigger>
        <SheetContent
          side={side}
          data-testid={`content-${side}`}
          showCloseButton={false}
        >
          <SheetHeader>
            <SheetTitle>Sheet</SheetTitle>
            <SheetDescription>Desc</SheetDescription>
          </SheetHeader>
          Body
          <SheetFooter>
            <SheetClose data-testid={`close-${side}`}>Close</SheetClose>
          </SheetFooter>
        </SheetContent>
      </Sheet>,
    );
    const content = screen.getByTestId(`content-${side}`);
    expect(content.getAttribute("data-slot")).toBe("sheet-content");
    expect(content.className).toContain(
      side === "right"
        ? "right-0"
        : side === "left"
          ? "left-0"
          : side === "top"
            ? "top-0"
            : "bottom-0",
    );
    expect(screen.getByTestId(`close-${side}`).getAttribute("data-slot")).toBe(
      "sheet-close",
    );
    expect(screen.getByTestId(`trigger-${side}`).getAttribute("data-slot")).toBe(
      "sheet-trigger",
    );
  }
});

test("sheet renders its built-in close button when asked", () => {
  render(
    <Sheet open>
      <SheetContent data-testid="content">
        <SheetTitle>Sheet</SheetTitle>
      </SheetContent>
    </Sheet>,
  );
  expect(
    screen.getAllByRole("button", { name: /close/i }).length,
  ).toBeGreaterThan(0);
});

test("dropdown menu renders portal, group, checkbox and radio items", () => {
  render(
    <DropdownMenu open>
      <DropdownMenuTrigger data-testid="trigger">Menu</DropdownMenuTrigger>
      <DropdownMenuPortal>
        <DropdownMenuContent data-testid="content">
          <DropdownMenuGroup data-testid="group">
            <DropdownMenuLabel data-testid="label">Label</DropdownMenuLabel>
            <DropdownMenuItem data-testid="item">Item</DropdownMenuItem>
            <DropdownMenuCheckboxItem data-testid="check" checked>
              Checked
              <DropdownMenuShortcut>⌘C</DropdownMenuShortcut>
            </DropdownMenuCheckboxItem>
            <DropdownMenuRadioGroup data-testid="radio-group" value="a">
              <DropdownMenuRadioItem data-testid="radio" value="a">
                A
              </DropdownMenuRadioItem>
            </DropdownMenuRadioGroup>
            <DropdownMenuSeparator data-testid="separator" />
          </DropdownMenuGroup>
        </DropdownMenuContent>
      </DropdownMenuPortal>
    </DropdownMenu>,
  );
  expect(screen.getByTestId("trigger").getAttribute("data-slot")).toBe(
    "dropdown-menu-trigger",
  );
  expect(screen.getByTestId("content").getAttribute("data-slot")).toBe(
    "dropdown-menu-content",
  );
  expect(screen.getByTestId("group").getAttribute("data-slot")).toBe(
    "dropdown-menu-group",
  );
  expect(screen.getByTestId("label").getAttribute("data-slot")).toBe(
    "dropdown-menu-label",
  );
  expect(screen.getByTestId("item").getAttribute("data-slot")).toBe(
    "dropdown-menu-item",
  );
  expect(screen.getByTestId("check").getAttribute("data-slot")).toBe(
    "dropdown-menu-checkbox-item",
  );
  expect(screen.getByTestId("radio-group").getAttribute("data-slot")).toBe(
    "dropdown-menu-radio-group",
  );
  expect(screen.getByTestId("radio").getAttribute("data-slot")).toBe(
    "dropdown-menu-radio-item",
  );
  expect(screen.getByTestId("separator").getAttribute("data-slot")).toBe(
    "dropdown-menu-separator",
  );
  expect(screen.getByTestId("radio").getAttribute("aria-checked")).toBe("true");
});

test("dropdown menu renders a submenu with its trigger and content", () => {
  render(
    <DropdownMenu open>
      <DropdownMenuTrigger>Menu</DropdownMenuTrigger>
      <DropdownMenuContent>
        <DropdownMenuSub open>
          <DropdownMenuSubTrigger data-testid="sub-trigger">
            More
          </DropdownMenuSubTrigger>
          <DropdownMenuSubContent data-testid="sub-content">
            <DropdownMenuItem>Nested</DropdownMenuItem>
          </DropdownMenuSubContent>
        </DropdownMenuSub>
      </DropdownMenuContent>
    </DropdownMenu>,
  );
  expect(screen.getByTestId("sub-trigger").getAttribute("data-slot")).toBe(
    "dropdown-menu-sub-trigger",
  );
  expect(screen.getByTestId("sub-content").getAttribute("data-slot")).toBe(
    "dropdown-menu-sub-content",
  );
});
