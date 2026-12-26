package com.quake.test;

import android.app.NativeActivity;
import android.content.Context;
import android.graphics.Color;
import android.graphics.Rect;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.text.method.PasswordTransformationMethod;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * NativeActivity subclass that hosts a genuine Android EditText dock synced live
 * with egui::TextEdit fields so users get full native Android keyboard behavior:
 * long-press Copy/Cut/Paste/Select All, cursor handles, clipboard chips,
 * autocorrect, swipe typing, voice dictation, and IME action keys.
 */
public class QuakeActivity extends NativeActivity {
    private static final int FLAG_PASSWORD = 1;
    private static final int FLAG_MULTILINE = 2;
    private static final int FLAG_EMAIL = 4;
    private static final int FLAG_NUMBER = 8;
    private static final int FLAG_SUBMIT_SEARCH = 16;
    private static final int FLAG_SUBMIT_SEND = 32;

    private FrameLayout overlayRoot;
    private LinearLayout inputDock;
    private LinearLayout pillBox;
    private EditText editText;
    private TextView revealBtn;
    private TextView actionBtn;

    private volatile int safeTopPx = 0;
    private volatile int safeBottomPx = 0;
    private volatile int imeBottomPx = 0;
    private volatile int overlayBarHeightPx = 0;

    private final Object lock = new Object();
    private volatile boolean inputOpen = false;
    private volatile String activeFieldId = "";
    private volatile String activeText = "";
    private volatile int textVersion = 0;
    private volatile boolean pendingSubmit = false;
    private volatile boolean pendingClosed = false;

    private boolean suppressWatcher = false;
    private boolean passwordVisible = false;
    private int currentFlags = 0;
    private boolean imeWasVisible = false;
    private long openedAtMs = 0L;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        buildNativeInputOverlay();
        installInsetsListener();
    }

    private int dp(float val) {
        return Math.round(TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, val, getResources().getDisplayMetrics()));
    }

    private void buildNativeInputOverlay() {
        overlayRoot = new FrameLayout(this);
        overlayRoot.setLayoutParams(new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT));

        inputDock = new LinearLayout(this);
        inputDock.setOrientation(LinearLayout.HORIZONTAL);
        inputDock.setGravity(Gravity.CENTER_VERTICAL);
        inputDock.setPadding(dp(12), dp(8), dp(12), dp(8));
        inputDock.setVisibility(View.GONE);
        inputDock.setClickable(true);
        inputDock.setFocusable(false);

        pillBox = new LinearLayout(this);
        pillBox.setOrientation(LinearLayout.HORIZONTAL);
        pillBox.setGravity(Gravity.CENTER_VERTICAL);
        pillBox.setPadding(dp(14), dp(2), dp(8), dp(2));
        LinearLayout.LayoutParams pillLp = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        pillBox.setLayoutParams(pillLp);

        editText = new EditText(this);
        editText.setBackground(null);
        editText.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15.5f);
        editText.setPadding(0, dp(9), dp(6), dp(9));
        editText.setMinHeight(dp(40));
        editText.setMaxLines(4);
        editText.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_YES);
        editText.setLayoutParams(new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        revealBtn = new TextView(this);
        revealBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);
        revealBtn.setTypeface(Typeface.DEFAULT_BOLD);
        revealBtn.setPadding(dp(8), dp(6), dp(8), dp(6));
        revealBtn.setText("Show");
        revealBtn.setVisibility(View.GONE);
        revealBtn.setOnClickListener(v -> togglePasswordVisibility());

        pillBox.addView(editText);
        pillBox.addView(revealBtn);

        actionBtn = new TextView(this);
        actionBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        actionBtn.setTypeface(Typeface.DEFAULT_BOLD);
        actionBtn.setGravity(Gravity.CENTER);
        actionBtn.setPadding(dp(16), dp(10), dp(16), dp(10));
        actionBtn.setMinHeight(dp(40));
        LinearLayout.LayoutParams actLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        actLp.leftMargin = dp(8);
        actionBtn.setLayoutParams(actLp);
        actionBtn.setOnClickListener(v -> handleActionSubmit());

        inputDock.addView(pillBox);
        inputDock.addView(actionBtn);

        FrameLayout.LayoutParams dockLp = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.BOTTOM);
        overlayRoot.addView(inputDock, dockLp);

        addContentView(overlayRoot, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT));

        editText.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {}

            @Override
            public void afterTextChanged(Editable s) {
                if (suppressWatcher) return;
                synchronized (lock) {
                    activeText = s == null ? "" : s.toString();
                    textVersion++;
                }
            }
        });

        editText.setOnEditorActionListener((v, actionId, event) -> {
            boolean isMultiline = (currentFlags & FLAG_MULTILINE) != 0;
            boolean isEnter = event != null
                    && event.getKeyCode() == KeyEvent.KEYCODE_ENTER
                    && event.getAction() == KeyEvent.ACTION_DOWN;
            if (!isMultiline && (actionId == EditorInfo.IME_ACTION_DONE
                    || actionId == EditorInfo.IME_ACTION_SEARCH
                    || actionId == EditorInfo.IME_ACTION_SEND
                    || actionId == EditorInfo.IME_ACTION_GO
                    || isEnter)) {
                handleActionSubmit();
                return true;
            }
            return false;
        });

        inputDock.addOnLayoutChangeListener((v, l, t, r, b, ol, ot, or, ob) -> {
            int h = (v.getVisibility() == View.VISIBLE) ? Math.max(0, b - t) : 0;
            overlayBarHeightPx = h;
        });
    }

    private void togglePasswordVisibility() {
        int selStart = editText.getSelectionStart();
        int selEnd = editText.getSelectionEnd();
        passwordVisible = !passwordVisible;
        if (passwordVisible) {
            editText.setTransformationMethod(null);
            revealBtn.setText("Hide");
        } else {
            editText.setTransformationMethod(PasswordTransformationMethod.getInstance());
            revealBtn.setText("Show");
        }
        int len = editText.getText() == null ? 0 : editText.getText().length();
        editText.setSelection(Math.max(0, Math.min(selStart, len)), Math.max(0, Math.min(selEnd, len)));
    }

    private void handleActionSubmit() {
        synchronized (lock) {
            activeText = editText.getText() == null ? "" : editText.getText().toString();
            textVersion++;
            pendingSubmit = true;
        }
        hideDockInternal(false);
    }

    private void installInsetsListener() {
        final View decor = getWindow().getDecorView();
        decor.setOnApplyWindowInsetsListener((v, insets) -> {
            if (Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets sys = insets.getInsets(
                        WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                android.graphics.Insets ime = insets.getInsets(WindowInsets.Type.ime());
                safeTopPx = Math.max(0, sys.top);
                safeBottomPx = Math.max(0, sys.bottom);
                imeBottomPx = Math.max(0, ime.bottom);
            } else {
                Rect visible = new Rect();
                decor.getWindowVisibleDisplayFrame(visible);
                int rootH = decor.getHeight();
                safeTopPx = Math.max(0, visible.top);
                int obscured = Math.max(0, rootH - visible.bottom);
                if (obscured > rootH / 6) {
                    imeBottomPx = obscured;
                    safeBottomPx = 0;
                } else {
                    imeBottomPx = 0;
                    safeBottomPx = obscured;
                }
            }
            updateDockPosition();
            return v.onApplyWindowInsets(insets);
        });
        decor.requestApplyInsets();
    }

    private void updateDockPosition() {
        if (inputDock == null) return;
        FrameLayout.LayoutParams lp = (FrameLayout.LayoutParams) inputDock.getLayoutParams();
        int targetBottom = Math.max(0, imeBottomPx);
        if (lp.bottomMargin != targetBottom) {
            lp.bottomMargin = targetBottom;
            inputDock.setLayoutParams(lp);
        }
        if (inputOpen) {
            if (imeBottomPx > dp(80)) {
                imeWasVisible = true;
            } else if (imeWasVisible && (SystemClock.uptimeMillis() - openedAtMs) > 450L) {
                // User dismissed soft keyboard via Back button or swipe-down.
                hideDockInternal(true);
            }
        }
    }

    public void openNativeInput(
            final String fieldId,
            final String initialText,
            final String hint,
            final int flags,
            final boolean isDark,
            final int accentArgb,
            final String actionLabel) {
        final String safeId = fieldId == null ? "" : fieldId;
        final String safeText = initialText == null ? "" : initialText;
        final String safeHint = hint == null ? "" : hint;
        final String safeAction = (actionLabel == null || actionLabel.isEmpty()) ? "Done" : actionLabel;

        runOnUiThread(() -> {
            if (editText == null || inputDock == null) return;
            boolean alreadySame = inputOpen && safeId.equals(activeFieldId);
            currentFlags = flags;
            openedAtMs = SystemClock.uptimeMillis();
            imeWasVisible = imeBottomPx > dp(80);

            int bgDock = isDark ? Color.rgb(20, 20, 24) : Color.rgb(248, 248, 250);
            int bgPill = isDark ? Color.rgb(34, 34, 40) : Color.WHITE;
            int fgText = isDark ? Color.WHITE : Color.rgb(20, 20, 24);
            int fgHint = isDark ? Color.rgb(156, 156, 166) : Color.rgb(120, 120, 130);

            inputDock.setBackgroundColor(bgDock);
            GradientDrawable pillBg = new GradientDrawable();
            pillBg.setColor(bgPill);
            pillBg.setCornerRadius(dp(22));
            pillBg.setStroke(dp(1.2f), accentArgb);
            pillBox.setBackground(pillBg);

            double lum = (0.299 * Color.red(accentArgb)
                    + 0.587 * Color.green(accentArgb)
                    + 0.114 * Color.blue(accentArgb));
            int actionFg = lum > 182.0 ? Color.BLACK : Color.WHITE;
            GradientDrawable actBg = new GradientDrawable();
            actBg.setColor(accentArgb);
            actBg.setCornerRadius(dp(20));
            actionBtn.setBackground(actBg);
            actionBtn.setTextColor(actionFg);
            actionBtn.setText(safeAction);

            editText.setTextColor(fgText);
            editText.setHintTextColor(fgHint);
            editText.setHint(safeHint);
            revealBtn.setTextColor(accentArgb);

            boolean isPassword = (flags & FLAG_PASSWORD) != 0;
            boolean isMultiline = (flags & FLAG_MULTILINE) != 0;
            boolean isEmail = (flags & FLAG_EMAIL) != 0;
            boolean isNumber = (flags & FLAG_NUMBER) != 0;

            int inputType;
            if (isPassword) {
                inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD;
            } else if (isNumber) {
                inputType = InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL;
            } else if (isEmail) {
                inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS;
            } else if (isMultiline) {
                inputType = InputType.TYPE_CLASS_TEXT
                        | InputType.TYPE_TEXT_FLAG_MULTI_LINE
                        | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
                        | InputType.TYPE_TEXT_FLAG_AUTO_CORRECT;
            } else {
                inputType = InputType.TYPE_CLASS_TEXT
                        | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
                        | InputType.TYPE_TEXT_FLAG_AUTO_CORRECT;
            }
            editText.setInputType(inputType);
            editText.setSingleLine(!isMultiline);
            editText.setMaxLines(isMultiline ? 5 : 1);

            passwordVisible = false;
            if (isPassword) {
                editText.setTransformationMethod(PasswordTransformationMethod.getInstance());
                revealBtn.setText("Show");
                revealBtn.setVisibility(View.VISIBLE);
            } else {
                editText.setTransformationMethod(null);
                revealBtn.setVisibility(View.GONE);
            }

            int imeOpts = EditorInfo.IME_FLAG_NO_EXTRACT_UI;
            if (isMultiline) {
                imeOpts |= EditorInfo.IME_ACTION_NONE;
            } else if ((flags & FLAG_SUBMIT_SEARCH) != 0) {
                imeOpts |= EditorInfo.IME_ACTION_SEARCH;
            } else if ((flags & FLAG_SUBMIT_SEND) != 0) {
                imeOpts |= EditorInfo.IME_ACTION_SEND;
            } else {
                imeOpts |= EditorInfo.IME_ACTION_DONE;
            }
            editText.setImeOptions(imeOpts);

            if (!alreadySame) {
                suppressWatcher = true;
                editText.setText(safeText);
                editText.setSelection(safeText.length());
                suppressWatcher = false;
                synchronized (lock) {
                    activeFieldId = safeId;
                    activeText = safeText;
                    pendingSubmit = false;
                    pendingClosed = false;
                    textVersion++;
                }
            }

            inputDock.setVisibility(View.VISIBLE);
            inputOpen = true;
            updateDockPosition();

            editText.requestFocus();
            InputMethodManager imm = (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
            if (imm != null) {
                imm.showSoftInput(editText, InputMethodManager.SHOW_IMPLICIT);
            }
        });
    }

    private void hideDockInternal(boolean closedBySystem) {
        if (inputDock != null) {
            inputDock.setVisibility(View.GONE);
        }
        overlayBarHeightPx = 0;
        inputOpen = false;
        imeWasVisible = false;
        if (editText != null) {
            editText.clearFocus();
            InputMethodManager imm = (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
            if (imm != null) {
                imm.hideSoftInputFromWindow(editText.getWindowToken(), 0);
            }
        }
        if (closedBySystem) {
            synchronized (lock) {
                pendingClosed = true;
            }
        }
    }

    public void closeNativeInput() {
        runOnUiThread(() -> hideDockInternal(false));
    }

    public int getSafeTopPx() {
        return safeTopPx;
    }

    public int getSafeBottomPx() {
        return safeBottomPx;
    }

    public int getImeBottomPx() {
        return Math.max(0, imeBottomPx) + (inputOpen ? Math.max(0, overlayBarHeightPx) : 0);
    }

    public boolean isNativeInputOpen() {
        return inputOpen;
    }

    public String getActiveFieldId() {
        synchronized (lock) {
            return activeFieldId;
        }
    }

    public int getTextVersion() {
        return textVersion;
    }

    public String getActiveText() {
        synchronized (lock) {
            return activeText;
        }
    }

    public boolean consumeSubmit() {
        synchronized (lock) {
            boolean v = pendingSubmit;
            pendingSubmit = false;
            return v;
        }
    }

    public boolean consumeClosed() {
        synchronized (lock) {
            boolean v = pendingClosed;
            pendingClosed = false;
            return v;
        }
    }
}
