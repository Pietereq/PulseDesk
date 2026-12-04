import React, { useMemo, useState } from 'react';
import {
  DndContext,
  DragEndEvent,
  DragOverlay,
  DragStartEvent,
  PointerSensor,
  closestCorners,
  useDroppable,
  useSensor,
  useSensors,
} from '@dnd-kit/core';
import {
  SortableContext,
  useSortable,
  verticalListSortingStrategy,
} from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import {
  AlertTriangle,
  Archive,
  ArchiveRestore,
  Calendar,
  CheckSquare,
  Play,
  Plus,
  Search,
  Square,
  Tag,
  Timer,
  Trash2,
  X,
} from 'lucide-react';
import { api } from '../lib/api';
import { formatDuration } from '../lib/format';
import type { KanbanCard, KanbanColumn } from '../types';

interface Props {
  columns: KanbanColumn[];
  showArchived: boolean;
  onToggleShowArchived: (show: boolean) => void;
  onRefresh: () => Promise<void>;
  activeFocusCardId: number | null;
  onStartFocus: (card: KanbanCard) => void;
}

const PRIORITY_META: Record<string, { label: string; bg: string; text: string }> = {
  high: { label: 'Wysoki', bg: 'rgba(239,68,68,0.15)', text: '#ef4444' },
  medium: { label: 'Średni', bg: 'rgba(245,158,11,0.16)', text: '#d97706' },
  low: { label: 'Niski', bg: 'rgba(16,185,129,0.15)', text: '#10b981' },
};

const LABEL_PRESETS = ['Projekt', 'Gra', 'Nauka', 'Pilne', 'Pomysł', 'Osobiste'];
const COL_COLORS = ['#3b82f6', '#f59e0b', '#10b981', '#a855f7', '#ec4899', '#06b6d4'];

interface SortableCardProps {
  card: KanbanCard;
  isFocusing: boolean;
  onClick: () => void;
  onStartFocus: (card: KanbanCard) => void;
}

const SortableCard: React.FC<SortableCardProps> = ({
  card,
  isFocusing,
  onClick,
  onStartFocus,
}) => {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id: `card-${card.id}`,
    data: { type: 'card', card },
  });

  const style: React.CSSProperties = {
    transform: CSS.Transform.toString(transform),
    transition,
    opacity: isDragging ? 0.35 : card.archived ? 0.65 : 1,
    borderColor: isFocusing ? 'var(--c1)' : undefined,
  };

  const prio = PRIORITY_META[card.priority] ?? PRIORITY_META.medium;
  const doneCount = card.subtasks.filter((s) => s.done).length;
  const totalSubs = card.subtasks.length;

  return (
    <div
      ref={setNodeRef}
      style={style}
      {...attributes}
      {...listeners}
      onClick={onClick}
      className="p-3 rounded-lg bg-[var(--surface-elevated)] hover:bg-[var(--surface-hover)] border border-[var(--border)] hover:border-[var(--border-strong)] cursor-grab active:cursor-grabbing transition flex flex-col gap-2 select-none group"
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex flex-wrap items-center gap-1.5">
          <span
            className="text-[10px] font-semibold px-1.5 py-0.5 rounded"
            style={{ background: prio.bg, color: prio.text }}
          >
            {prio.label}
          </span>
          {card.archived && (
            <span className="text-[10px] font-semibold px-1.5 py-0.5 rounded bg-[var(--surface-subtle)] border border-[var(--border)] text-[var(--text-muted)]">
              Archiwum
            </span>
          )}
          {card.labels.map((lb) => (
            <span
              key={lb}
              className="text-[10px] font-medium px-1.5 py-0.5 rounded bg-[var(--surface-subtle)] border border-[var(--border-subtle)] text-[var(--text-secondary)]"
            >
              {lb}
            </span>
          ))}
        </div>

        {!card.archived && (
          <button
            onPointerDown={(e) => e.stopPropagation()}
            onClick={(e) => {
              e.stopPropagation();
              onStartFocus(card);
            }}
            title="Uruchom Focus Timer / Pomodoro dla tego zadania"
            className={`px-2 py-0.5 rounded-md text-[10.5px] font-semibold inline-flex items-center gap-1 shrink-0 cursor-pointer transition ${
              isFocusing
                ? 'accent-bg text-white'
                : 'bg-[var(--surface-subtle)] border border-[var(--border-subtle)] text-[var(--text-secondary)] hover:text-[var(--text)] opacity-80 group-hover:opacity-100'
            }`}
          >
            <Play className="w-2.5 h-2.5" />
            {isFocusing ? 'Aktywne' : 'Pracuj'}
          </button>
        )}
      </div>

      <div className="text-[13px] font-semibold text-[var(--text)] leading-snug">{card.title}</div>

      {card.description && (
        <p className="text-[11.5px] text-[var(--text-muted)] line-clamp-2 leading-relaxed">
          {card.description}
        </p>
      )}

      {(card.dueDate || totalSubs > 0 || card.trackedSeconds > 0) && (
        <div className="flex items-center justify-between gap-2 pt-1 text-[11px] text-[var(--text-muted)] tabular-nums">
          <div className="flex items-center gap-2.5">
            {card.dueDate && (
              <span className="inline-flex items-center gap-1">
                <Calendar className="w-3 h-3" />
                {card.dueDate}
              </span>
            )}
            {card.trackedSeconds > 0 && (
              <span
                className="inline-flex items-center gap-1 font-semibold"
                style={{ color: 'var(--c1)' }}
                title="Zalogowany czas w trybie Focus Timer"
              >
                <Timer className="w-3 h-3" />
                {formatDuration(card.trackedSeconds, true)}
              </span>
            )}
          </div>
          {totalSubs > 0 && (
            <span
              className={`inline-flex items-center gap-1 font-semibold ${
                doneCount === totalSubs ? 'text-emerald-500' : 'text-[var(--text-secondary)]'
              }`}
            >
              <CheckSquare className="w-3 h-3" />
              {doneCount}/{totalSubs}
            </span>
          )}
        </div>
      )}

      {totalSubs > 0 && (
        <div className="h-1 w-full rounded-full bg-[var(--bar-track)] overflow-hidden">
          <div
            className="h-full rounded-full accent-bg transition-all"
            style={{ width: `${(doneCount / totalSubs) * 100}%` }}
          />
        </div>
      )}
    </div>
  );
};

interface ColumnDropProps {
  column: KanbanColumn;
  visibleCards: KanbanCard[];
  activeFocusCardId: number | null;
  onQuickAdd: (colId: number, title: string) => Promise<void>;
  onRequestDeleteColumn: (col: KanbanColumn) => void;
  onSelectCard: (card: KanbanCard) => void;
  onStartFocus: (card: KanbanCard) => void;
}

const ColumnContainer: React.FC<ColumnDropProps> = ({
  column,
  visibleCards,
  activeFocusCardId,
  onQuickAdd,
  onRequestDeleteColumn,
  onSelectCard,
  onStartFocus,
}) => {
  const { setNodeRef, isOver } = useDroppable({
    id: `col-${column.id}`,
    data: { type: 'column', columnId: column.id },
  });
  const [adding, setAdding] = useState(false);
  const [newTitle, setNewTitle] = useState('');

  const handleSubmit = async () => {
    if (!newTitle.trim()) return;
    await onQuickAdd(column.id, newTitle.trim());
    setNewTitle('');
    setAdding(false);
  };

  return (
    <div
      ref={setNodeRef}
      className="w-[316px] shrink-0 pd-card p-3.5 flex flex-col gap-3 max-h-[calc(100vh-235px)] transition"
      style={isOver ? { borderColor: 'var(--c1)' } : undefined}
    >
      <div className="flex items-center justify-between gap-2 px-1">
        <div className="flex items-center gap-2 min-w-0">
          <span
            className="w-2.5 h-2.5 rounded-full shrink-0"
            style={{ background: column.color }}
          />
          <h3 className="text-[13.5px] font-semibold text-[var(--text)] truncate">
            {column.title}
          </h3>
          <span className="text-[11px] font-semibold px-1.5 py-0.5 rounded bg-[var(--surface-subtle)] border border-[var(--border-subtle)] text-[var(--text-muted)] tabular-nums">
            {visibleCards.length}
          </span>
        </div>

        <button
          onClick={() => onRequestDeleteColumn(column)}
          title="Usuń kolumnę"
          className="p-1 rounded-md text-[var(--text-muted)] hover:text-rose-500 hover:bg-[var(--surface-hover)] cursor-pointer"
        >
          <Trash2 className="w-3.5 h-3.5" />
        </button>
      </div>

      <SortableContext
        items={visibleCards.map((c) => `card-${c.id}`)}
        strategy={verticalListSortingStrategy}
      >
        <div className="flex flex-col gap-2 overflow-y-auto pr-0.5 min-h-[60px]">
          {visibleCards.map((card) => (
            <SortableCard
              key={card.id}
              card={card}
              isFocusing={activeFocusCardId === card.id}
              onClick={() => onSelectCard(card)}
              onStartFocus={onStartFocus}
            />
          ))}
        </div>
      </SortableContext>

      {adding ? (
        <div className="flex flex-col gap-2 p-2.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-strong)]">
          <input
            value={newTitle}
            onChange={(e) => setNewTitle(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') handleSubmit();
              if (e.key === 'Escape') setAdding(false);
            }}
            placeholder="Tytuł zadania..."
            className="bg-transparent text-xs text-[var(--text)] placeholder-[var(--text-muted)] outline-none"
            autoFocus
          />
          <div className="flex items-center gap-1.5">
            <button
              onClick={handleSubmit}
              className="px-3 py-1 rounded-md accent-bg text-white text-xs font-semibold cursor-pointer"
            >
              Dodaj
            </button>
            <button
              onClick={() => setAdding(false)}
              className="pd-btn px-2 py-1 rounded-md text-xs cursor-pointer"
            >
              Anuluj
            </button>
          </div>
        </div>
      ) : (
        <button
          onClick={() => setAdding(true)}
          className="w-full py-2 rounded-lg border border-dashed border-[var(--border-strong)] hover:bg-[var(--surface-hover)] text-xs font-medium text-[var(--text-muted)] hover:text-[var(--text)] flex items-center justify-center gap-1.5 cursor-pointer transition"
        >
          <Plus className="w-3.5 h-3.5" />
          Dodaj kartę
        </button>
      )}
    </div>
  );
};

export const KanbanPage: React.FC<Props> = ({
  columns,
  showArchived,
  onToggleShowArchived,
  onRefresh,
  activeFocusCardId,
  onStartFocus,
}) => {
  const [activeCard, setActiveCard] = useState<KanbanCard | null>(null);
  const [editingCardId, setEditingCardId] = useState<number | null>(null);
  const [confirmDeleteCol, setConfirmDeleteCol] = useState<KanbanColumn | null>(null);
  const [newColTitle, setNewColTitle] = useState('');
  const [newColColor, setNewColColor] = useState(COL_COLORS[0]);
  const [showAddCol, setShowAddCol] = useState(false);

  // Search & Filter state
  const [searchQuery, setSearchQuery] = useState('');
  const [priorityFilter, setPriorityFilter] = useState<'all' | 'high' | 'medium' | 'low'>('all');
  const [labelFilter, setLabelFilter] = useState<string>('all');

  const editingCard = useMemo(() => {
    if (editingCardId === null) return null;
    for (const col of columns) {
      const found = col.cards.find((c) => c.id === editingCardId);
      if (found) return found;
    }
    return null;
  }, [columns, editingCardId]);

  const [draftTitle, setDraftTitle] = useState('');
  const [draftDesc, setDraftDesc] = useState('');
  const [draftPriority, setDraftPriority] = useState('medium');
  const [draftLabels, setDraftLabels] = useState<string[]>([]);
  const [draftDue, setDraftDue] = useState('');
  const [newSubtask, setNewSubtask] = useState('');

  const openCardEditor = (card: KanbanCard) => {
    setEditingCardId(card.id);
    setDraftTitle(card.title);
    setDraftDesc(card.description);
    setDraftPriority(card.priority);
    setDraftLabels(card.labels);
    setDraftDue(card.dueDate ?? '');
    setNewSubtask('');
  };

  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 6 } })
  );

  const filterCard = (card: KanbanCard) => {
    const q = searchQuery.trim().toLowerCase();
    if (
      q &&
      !card.title.toLowerCase().includes(q) &&
      !card.description.toLowerCase().includes(q) &&
      !card.labels.some((l) => l.toLowerCase().includes(q))
    ) {
      return false;
    }
    if (priorityFilter !== 'all' && card.priority !== priorityFilter) return false;
    if (labelFilter !== 'all' && !card.labels.includes(labelFilter)) return false;
    return true;
  };

  const handleDragStart = (event: DragStartEvent) => {
    const data = event.active.data.current;
    if (data?.type === 'card') {
      setActiveCard(data.card as KanbanCard);
    }
  };

  const handleDragEnd = async (event: DragEndEvent) => {
    setActiveCard(null);
    const { active, over } = event;
    if (!over) return;

    const activeIdStr = String(active.id);
    const overIdStr = String(over.id);
    if (!activeIdStr.startsWith('card-')) return;
    const cardId = Number(activeIdStr.replace('card-', ''));

    let targetColId: number | null = null;
    let targetIdx = 0;

    if (overIdStr.startsWith('col-')) {
      targetColId = Number(overIdStr.replace('col-', ''));
      const col = columns.find((c) => c.id === targetColId);
      targetIdx = col ? col.cards.length : 0;
    } else if (overIdStr.startsWith('card-')) {
      const overCardId = Number(overIdStr.replace('card-', ''));
      for (const col of columns) {
        const idx = col.cards.findIndex((c) => c.id === overCardId);
        if (idx !== -1) {
          targetColId = col.id;
          targetIdx = idx;
          break;
        }
      }
    }

    if (targetColId !== null) {
      await api.moveKanbanCard(cardId, targetColId, targetIdx);
      await onRefresh();
    }
  };

  const handleQuickAdd = async (colId: number, title: string) => {
    await api.createKanbanCard({
      columnId: colId,
      title,
      description: '',
      priority: 'medium',
      labels: [],
      dueDate: null,
    });
    await onRefresh();
  };

  const handleCreateColumn = async () => {
    if (!newColTitle.trim()) return;
    await api.createKanbanColumn(newColTitle.trim(), newColColor);
    setNewColTitle('');
    setShowAddCol(false);
    await onRefresh();
  };

  const handleConfirmDeleteColumn = async () => {
    if (!confirmDeleteCol) return;
    await api.deleteKanbanColumn(confirmDeleteCol.id);
    setConfirmDeleteCol(null);
    await onRefresh();
  };

  const handleSaveCard = async () => {
    if (!editingCard || !draftTitle.trim()) return;
    await api.updateKanbanCard({
      id: editingCard.id,
      title: draftTitle.trim(),
      description: draftDesc,
      priority: draftPriority,
      labels: draftLabels,
      dueDate: draftDue || null,
      archived: editingCard.archived,
    });
    await onRefresh();
    setEditingCardId(null);
  };

  const handleToggleArchiveCard = async () => {
    if (!editingCard) return;
    await api.archiveKanbanCard(editingCard.id, !editingCard.archived);
    setEditingCardId(null);
    await onRefresh();
  };

  const handleDeleteCard = async () => {
    if (!editingCard) return;
    await api.deleteKanbanCard(editingCard.id);
    setEditingCardId(null);
    await onRefresh();
  };

  const handleAddSubtask = async () => {
    if (!editingCard || !newSubtask.trim()) return;
    await api.addKanbanSubtask(editingCard.id, newSubtask.trim());
    setNewSubtask('');
    await onRefresh();
  };

  const toggleLabel = (lb: string) => {
    setDraftLabels((prev) => (prev.includes(lb) ? prev.filter((x) => x !== lb) : [...prev, lb]));
  };

  return (
    <div className="flex flex-col gap-4 h-full">
      <div className="pd-card p-3.5 flex flex-wrap items-center justify-between gap-3">
        <div className="flex flex-wrap items-center gap-2">
          <div className="pd-input flex items-center gap-2 px-3 py-1.5 rounded-lg">
            <Search className="w-3.5 h-3.5 text-[var(--text-muted)]" />
            <input
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Szukaj zadań..."
              className="bg-transparent text-xs text-[var(--text)] placeholder-[var(--text-muted)] outline-none w-40"
            />
          </div>

          <select
            value={priorityFilter}
            onChange={(e) => setPriorityFilter(e.target.value as 'all' | 'high' | 'medium' | 'low')}
            className="pd-input px-2.5 py-1.5 rounded-lg text-xs cursor-pointer"
          >
            <option value="all">Wszystkie priorytety</option>
            <option value="high">Wysoki</option>
            <option value="medium">Średni</option>
            <option value="low">Niski</option>
          </select>

          <select
            value={labelFilter}
            onChange={(e) => setLabelFilter(e.target.value)}
            className="pd-input px-2.5 py-1.5 rounded-lg text-xs cursor-pointer"
          >
            <option value="all">Wszystkie etykiety</option>
            {LABEL_PRESETS.map((lb) => (
              <option key={lb} value={lb}>
                {lb}
              </option>
            ))}
          </select>

          <label className="inline-flex items-center gap-1.5 text-xs text-[var(--text-secondary)] cursor-pointer select-none px-2.5 py-1.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)]">
            <input
              type="checkbox"
              checked={showArchived}
              onChange={(e) => onToggleShowArchived(e.target.checked)}
              className="accent-[var(--c1)]"
            />
            Pokaż archiwum
          </label>
        </div>

        <button
          onClick={() => setShowAddCol(true)}
          className="px-3.5 py-1.5 rounded-lg accent-bg text-white text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
        >
          <Plus className="w-4 h-4" />
          Nowa kolumna
        </button>
      </div>

      <DndContext
        sensors={sensors}
        collisionDetection={closestCorners}
        onDragStart={handleDragStart}
        onDragEnd={handleDragEnd}
      >
        <div className="flex items-start gap-4 overflow-x-auto pb-4 flex-1">
          {columns.map((col) => (
            <ColumnContainer
              key={col.id}
              column={col}
              visibleCards={col.cards.filter(filterCard)}
              activeFocusCardId={activeFocusCardId}
              onQuickAdd={handleQuickAdd}
              onRequestDeleteColumn={(c) => setConfirmDeleteCol(c)}
              onSelectCard={openCardEditor}
              onStartFocus={onStartFocus}
            />
          ))}

          {showAddCol && (
            <div className="w-[300px] shrink-0 pd-card p-4 flex flex-col gap-3">
              <input
                value={newColTitle}
                onChange={(e) => setNewColTitle(e.target.value)}
                onKeyDown={(e) => e.key === 'Enter' && handleCreateColumn()}
                placeholder="Nazwa kolumny..."
                className="pd-input px-3 py-2 rounded-lg text-xs"
                autoFocus
              />
              <div className="flex items-center gap-1.5">
                {COL_COLORS.map((c) => (
                  <button
                    key={c}
                    onClick={() => setNewColColor(c)}
                    className={`w-5 h-5 rounded-full cursor-pointer border-2 ${
                      newColColor === c ? 'border-[var(--text)] scale-110' : 'border-transparent'
                    }`}
                    style={{ background: c }}
                  />
                ))}
              </div>
              <div className="flex items-center gap-2">
                <button
                  onClick={handleCreateColumn}
                  className="px-3 py-1.5 rounded-lg accent-bg text-white text-xs font-semibold cursor-pointer"
                >
                  Utwórz
                </button>
                <button
                  onClick={() => setShowAddCol(false)}
                  className="pd-btn px-3 py-1.5 rounded-lg text-xs cursor-pointer"
                >
                  Anuluj
                </button>
              </div>
            </div>
          )}
        </div>

        <DragOverlay>
          {activeCard ? (
            <div
              className="p-3 rounded-lg border shadow-xl w-[300px]"
              style={{ background: 'var(--modal-bg)', borderColor: 'var(--c1)' }}
            >
              <div className="text-[13px] font-semibold text-[var(--text)]">{activeCard.title}</div>
            </div>
          ) : null}
        </DragOverlay>
      </DndContext>

      {/* Column Delete Confirmation Modal */}
      {confirmDeleteCol && (
        <div
          className="fixed inset-0 z-50 bg-black/65 backdrop-blur-sm flex items-center justify-center p-4"
          onClick={() => setConfirmDeleteCol(null)}
        >
          <div
            className="w-full max-w-md pd-card p-5 flex flex-col gap-4 shadow-2xl border border-rose-500/40"
            style={{ background: 'var(--modal-bg)' }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-start gap-3">
              <div className="p-2 rounded-lg bg-rose-500/15 text-rose-500 shrink-0">
                <AlertTriangle className="w-5 h-5" />
              </div>
              <div>
                <h3 className="text-[15px] font-bold text-[var(--text)]">
                  Usunąć kolumnę „{confirmDeleteCol.title}”?
                </h3>
                <p className="text-xs text-[var(--text-muted)] mt-1 leading-relaxed">
                  {confirmDeleteCol.cards.length > 0
                    ? `Ta kolumna zawiera ${confirmDeleteCol.cards.length} kart(y). Usunięcie kolumny trwale usunie wszystkie zadania w środku (wraz z podzadaniami i zalogowanym czasem).`
                    : 'Ta kolumna jest pusta i zostanie trwale usunięta.'}
                </p>
              </div>
            </div>
            <div className="flex items-center justify-end gap-2 pt-2 border-t border-[var(--border-subtle)]">
              <button
                onClick={() => setConfirmDeleteCol(null)}
                className="pd-btn px-3.5 py-1.5 rounded-lg text-xs font-medium cursor-pointer"
              >
                Anuluj
              </button>
              <button
                onClick={handleConfirmDeleteColumn}
                className="px-4 py-1.5 rounded-lg bg-rose-600 hover:bg-rose-500 text-white text-xs font-semibold cursor-pointer"
              >
                Tak, usuń kolumnę
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Card Editor Modal */}
      {editingCard && (
        <div
          className="fixed inset-0 z-50 bg-black/65 backdrop-blur-sm flex items-center justify-center p-4"
          onClick={() => setEditingCardId(null)}
        >
          <div
            className="w-full max-w-xl pd-card p-6 flex flex-col gap-4 max-h-[88vh] overflow-y-auto shadow-2xl"
            style={{ background: 'var(--modal-bg)', borderColor: 'var(--border-strong)' }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between gap-2">
              <input
                value={draftTitle}
                onChange={(e) => setDraftTitle(e.target.value)}
                className="flex-1 bg-transparent text-lg font-bold text-[var(--text)] outline-none border-b border-transparent focus:border-[var(--border-strong)] pb-1"
              />
              <button
                onClick={() => setEditingCardId(null)}
                className="pd-btn p-1.5 rounded-lg cursor-pointer"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            {editingCard.trackedSeconds > 0 && (
              <div className="px-3 py-2 rounded-lg bg-[var(--accent-soft)] border border-[var(--accent-border)] text-xs flex items-center justify-between">
                <span className="inline-flex items-center gap-1.5 font-medium text-[var(--text)]">
                  <Timer className="w-3.5 h-3.5" style={{ color: 'var(--c1)' }} />
                  Zalogowany czas pracy nad tym zadaniem:
                </span>
                <strong className="tabular-nums text-[var(--text)]">
                  {formatDuration(editingCard.trackedSeconds)}
                </strong>
              </div>
            )}

            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="text-[11px] text-[var(--text-muted)] block mb-1">Priorytet</label>
                <select
                  value={draftPriority}
                  onChange={(e) => setDraftPriority(e.target.value)}
                  className="pd-input w-full px-3 py-2 rounded-lg text-xs"
                >
                  <option value="low">Niski</option>
                  <option value="medium">Średni</option>
                  <option value="high">Wysoki</option>
                </select>
              </div>
              <div>
                <label className="text-[11px] text-[var(--text-muted)] block mb-1">
                  Termin (opcjonalnie)
                </label>
                <input
                  type="date"
                  value={draftDue}
                  onChange={(e) => setDraftDue(e.target.value)}
                  className="pd-input w-full px-3 py-2 rounded-lg text-xs"
                />
              </div>
            </div>

            <div>
              <label className="text-[11px] text-[var(--text-muted)] flex items-center gap-1 mb-1.5">
                <Tag className="w-3 h-3" /> Etykiety
              </label>
              <div className="flex flex-wrap gap-1.5">
                {LABEL_PRESETS.map((lb) => {
                  const active = draftLabels.includes(lb);
                  return (
                    <button
                      key={lb}
                      onClick={() => toggleLabel(lb)}
                      className={`px-2.5 py-1 rounded-md text-[11px] font-medium cursor-pointer border transition ${
                        active
                          ? 'accent-pill font-semibold'
                          : 'bg-[var(--surface-subtle)] border-[var(--border)] text-[var(--text-muted)] hover:text-[var(--text)]'
                      }`}
                    >
                      {lb}
                    </button>
                  );
                })}
              </div>
            </div>

            <div>
              <label className="text-[11px] text-[var(--text-muted)] block mb-1">
                Opis / notatki
              </label>
              <textarea
                value={draftDesc}
                onChange={(e) => setDraftDesc(e.target.value)}
                rows={3}
                placeholder="Dodaj szczegóły zadania..."
                className="pd-input w-full px-3 py-2 rounded-lg text-xs resize-none"
              />
            </div>

            <div className="flex flex-col gap-2">
              <label className="text-[11px] text-[var(--text-muted)] font-semibold tabular-nums">
                Checklista podzadań ({editingCard.subtasks.filter((s) => s.done).length}/
                {editingCard.subtasks.length})
              </label>

              <div className="flex flex-col gap-1.5">
                {editingCard.subtasks.map((sub) => (
                  <div
                    key={sub.id}
                    className="flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)]"
                  >
                    <button
                      onClick={async () => {
                        await api.toggleKanbanSubtask(sub.id, !sub.done);
                        await onRefresh();
                      }}
                      className="flex items-center gap-2 text-xs text-left flex-1 cursor-pointer"
                    >
                      {sub.done ? (
                        <CheckSquare className="w-4 h-4 text-emerald-500 shrink-0" />
                      ) : (
                        <Square className="w-4 h-4 text-[var(--text-muted)] shrink-0" />
                      )}
                      <span
                        className={
                          sub.done ? 'line-through text-[var(--text-muted)]' : 'text-[var(--text)]'
                        }
                      >
                        {sub.title}
                      </span>
                    </button>
                    <button
                      onClick={async () => {
                        await api.deleteKanbanSubtask(sub.id);
                        await onRefresh();
                      }}
                      className="text-[var(--text-muted)] hover:text-rose-500 cursor-pointer"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  </div>
                ))}
              </div>

              <div className="flex items-center gap-2">
                <input
                  value={newSubtask}
                  onChange={(e) => setNewSubtask(e.target.value)}
                  onKeyDown={(e) => e.key === 'Enter' && handleAddSubtask()}
                  placeholder="Dodaj podzadanie i naciśnij Enter..."
                  className="pd-input flex-1 px-3 py-1.5 rounded-lg text-xs"
                />
                <button
                  onClick={handleAddSubtask}
                  className="pd-btn px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer"
                >
                  + Dodaj
                </button>
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-2 pt-3 border-t border-[var(--border-subtle)]">
              <div className="flex items-center gap-2">
                <button
                  onClick={handleDeleteCard}
                  className="px-3 py-2 rounded-lg bg-rose-500/15 hover:bg-rose-500/25 border border-rose-500/35 text-rose-500 text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                  Usuń
                </button>
                <button
                  onClick={handleToggleArchiveCard}
                  className="pd-btn px-3 py-2 rounded-lg text-xs font-medium flex items-center gap-1.5 cursor-pointer"
                >
                  {editingCard.archived ? (
                    <>
                      <ArchiveRestore className="w-3.5 h-3.5" />
                      Przywróć z archiwum
                    </>
                  ) : (
                    <>
                      <Archive className="w-3.5 h-3.5" />
                      Archiwizuj
                    </>
                  )}
                </button>
              </div>
              <button
                onClick={handleSaveCard}
                className="px-5 py-2 rounded-lg accent-bg text-white text-xs font-semibold cursor-pointer"
              >
                Zapisz zmiany
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
