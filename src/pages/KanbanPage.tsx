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
  Calendar,
  CheckSquare,
  Plus,
  Square,
  Tag,
  Trash2,
  X,
} from 'lucide-react';
import { api } from '../lib/api';
import type { KanbanCard, KanbanColumn } from '../types';

interface Props {
  columns: KanbanColumn[];
  onRefresh: () => Promise<void>;
}

const PRIORITY_META: Record<string, { label: string; bg: string; text: string }> = {
  high: { label: 'Wysoki', bg: 'rgba(239,68,68,0.18)', text: '#fca5a5' },
  medium: { label: 'Średni', bg: 'rgba(245,158,11,0.18)', text: '#fcd34d' },
  low: { label: 'Niski', bg: 'rgba(16,185,129,0.18)', text: '#6ee7b7' },
};

const LABEL_PRESETS = ['Projekt', 'Gra', 'Nauka', 'Pilne', 'Pomysł', 'Osobiste'];
const COL_COLORS = ['#4C8BF5', '#f59e0b', '#10b981', '#a855f7', '#ec4899', '#06b6d4'];

interface SortableCardProps {
  card: KanbanCard;
  onClick: () => void;
}

const SortableCard: React.FC<SortableCardProps> = ({ card, onClick }) => {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({
    id: `card-${card.id}`,
    data: { type: 'card', card },
  });

  const style: React.CSSProperties = {
    transform: CSS.Transform.toString(transform),
    transition,
    opacity: isDragging ? 0.35 : 1,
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
      className="p-3.5 rounded-xl bg-[#151a28]/90 hover:bg-[#1a2133] border border-white/[0.08] hover:border-white/[0.18] cursor-grab active:cursor-grabbing transition flex flex-col gap-2 select-none shadow-sm"
    >
      {/* Labels + Priority */}
      <div className="flex flex-wrap items-center gap-1.5">
        <span
          className="text-[10px] font-bold px-1.5 py-0.5 rounded-md"
          style={{ background: prio.bg, color: prio.text }}
        >
          {prio.label}
        </span>
        {card.labels.map((lb) => (
          <span
            key={lb}
            className="text-[10px] font-semibold px-1.5 py-0.5 rounded-md bg-white/[0.07] text-[#cbd5e1]"
          >
            {lb}
          </span>
        ))}
      </div>

      <div className="text-[13.5px] font-semibold text-white leading-snug">{card.title}</div>

      {card.description && (
        <p className="text-[11.5px] text-[#8b95b0] line-clamp-2 leading-relaxed">
          {card.description}
        </p>
      )}

      {/* Footer: due date & subtasks */}
      {(card.dueDate || totalSubs > 0) && (
        <div className="flex items-center justify-between gap-2 pt-1 text-[11px] text-[#8b95b0]">
          {card.dueDate ? (
            <span className="inline-flex items-center gap-1">
              <Calendar className="w-3 h-3" />
              {card.dueDate}
            </span>
          ) : (
            <span />
          )}
          {totalSubs > 0 && (
            <span
              className={`inline-flex items-center gap-1 font-semibold ${
                doneCount === totalSubs ? 'text-emerald-400' : 'text-[#9aa4bf]'
              }`}
            >
              <CheckSquare className="w-3 h-3" />
              {doneCount}/{totalSubs}
            </span>
          )}
        </div>
      )}

      {totalSubs > 0 && (
        <div className="h-1 w-full rounded-full bg-white/[0.07] overflow-hidden">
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
  onQuickAdd: (colId: number, title: string) => Promise<void>;
  onDeleteColumn: (colId: number) => Promise<void>;
  onSelectCard: (card: KanbanCard) => void;
}

const ColumnContainer: React.FC<ColumnDropProps> = ({
  column,
  onQuickAdd,
  onDeleteColumn,
  onSelectCard,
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
      className={`w-[320px] shrink-0 glass-card p-3.5 flex flex-col gap-3 max-h-[calc(100vh-190px)] transition ${
        isOver ? 'border-[var(--c1)] bg-white/[0.05]' : ''
      }`}
    >
      {/* Column Header */}
      <div className="flex items-center justify-between gap-2 px-1">
        <div className="flex items-center gap-2 min-w-0">
          <span
            className="w-2.5 h-2.5 rounded-full shrink-0"
            style={{ background: column.color }}
          />
          <h3 className="text-[14px] font-bold text-white truncate">{column.title}</h3>
          <span className="text-[11px] font-semibold px-1.5 py-0.5 rounded-md bg-white/[0.07] text-[#9aa4bf]">
            {column.cards.length}
          </span>
        </div>

        <button
          onClick={() => onDeleteColumn(column.id)}
          title="Usuń kolumnę"
          className="p-1 rounded-lg text-[#64748b] hover:text-rose-400 hover:bg-white/[0.06] cursor-pointer"
        >
          <Trash2 className="w-3.5 h-3.5" />
        </button>
      </div>

      {/* Cards list */}
      <SortableContext
        items={column.cards.map((c) => `card-${c.id}`)}
        strategy={verticalListSortingStrategy}
      >
        <div className="flex flex-col gap-2.5 overflow-y-auto pr-0.5 min-h-[60px]">
          {column.cards.map((card) => (
            <SortableCard key={card.id} card={card} onClick={() => onSelectCard(card)} />
          ))}
        </div>
      </SortableContext>

      {/* Quick add card */}
      {adding ? (
        <div className="flex flex-col gap-2 p-2.5 rounded-xl bg-white/[0.04] border border-white/15">
          <input
            value={newTitle}
            onChange={(e) => setNewTitle(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter') handleSubmit();
              if (e.key === 'Escape') setAdding(false);
            }}
            placeholder="Tytuł zadania..."
            className="bg-transparent text-xs text-white placeholder-[#64748b] outline-none"
            autoFocus
          />
          <div className="flex items-center gap-1.5">
            <button
              onClick={handleSubmit}
              className="px-3 py-1 rounded-lg accent-bg text-white text-xs font-semibold cursor-pointer"
            >
              Dodaj
            </button>
            <button
              onClick={() => setAdding(false)}
              className="px-2 py-1 rounded-lg bg-white/[0.06] text-xs text-[#9aa4bf] cursor-pointer"
            >
              Anuluj
            </button>
          </div>
        </div>
      ) : (
        <button
          onClick={() => setAdding(true)}
          className="w-full py-2 rounded-xl border border-dashed border-white/15 hover:border-white/30 hover:bg-white/[0.04] text-xs font-semibold text-[#9aa4bf] hover:text-white flex items-center justify-center gap-1.5 cursor-pointer transition"
        >
          <Plus className="w-3.5 h-3.5" />
          Dodaj kartę
        </button>
      )}
    </div>
  );
};

export const KanbanPage: React.FC<Props> = ({ columns, onRefresh }) => {
  const [activeCard, setActiveCard] = useState<KanbanCard | null>(null);
  const [editingCardId, setEditingCardId] = useState<number | null>(null);
  const [newColTitle, setNewColTitle] = useState('');
  const [newColColor, setNewColColor] = useState(COL_COLORS[0]);
  const [showAddCol, setShowAddCol] = useState(false);

  // Card modal state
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

  const handleDeleteColumn = async (colId: number) => {
    await api.deleteKanbanColumn(colId);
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
      archived: false,
    });
    await onRefresh();
    setEditingCardId(null);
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
      <div className="flex items-center justify-between flex-wrap gap-2">
        <div>
          <h2 className="text-lg font-bold text-white">Tablica Zadań (Kanban)</h2>
          <p className="text-xs text-[#8b95b0]">
            Przeciągaj karty między kolumnami jak w Trello — wszystko zapisywane lokalnie w SQLite
          </p>
        </div>
        <button
          onClick={() => setShowAddCol(true)}
          className="px-3.5 py-2 rounded-xl accent-bg text-white text-xs font-semibold flex items-center gap-1.5 cursor-pointer shadow-sm"
        >
          <Plus className="w-4 h-4" />
          Nowa kolumna
        </button>
      </div>

      {/* Horizontal Kanban Columns */}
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
              onQuickAdd={handleQuickAdd}
              onDeleteColumn={handleDeleteColumn}
              onSelectCard={openCardEditor}
            />
          ))}

          {showAddCol && (
            <div className="w-[300px] shrink-0 glass-card p-4 flex flex-col gap-3">
              <input
                value={newColTitle}
                onChange={(e) => setNewColTitle(e.target.value)}
                onKeyDown={(e) => e.key === 'Enter' && handleCreateColumn()}
                placeholder="Nazwa kolumny (np. Pomysły)..."
                className="px-3 py-2 rounded-xl bg-white/[0.06] border border-white/15 text-xs text-white outline-none"
                autoFocus
              />
              <div className="flex items-center gap-1.5">
                {COL_COLORS.map((c) => (
                  <button
                    key={c}
                    onClick={() => setNewColColor(c)}
                    className={`w-6 h-6 rounded-full cursor-pointer border-2 ${
                      newColColor === c ? 'border-white scale-110' : 'border-transparent'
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
                  className="px-3 py-1.5 rounded-lg bg-white/[0.06] text-xs text-[#9aa4bf] cursor-pointer"
                >
                  Anuluj
                </button>
              </div>
            </div>
          )}
        </div>

        <DragOverlay>
          {activeCard ? (
            <div className="p-3.5 rounded-xl bg-[#1c2336] border border-[var(--c1)] shadow-2xl w-[300px]">
              <div className="text-[13.5px] font-semibold text-white">{activeCard.title}</div>
            </div>
          ) : null}
        </DragOverlay>
      </DndContext>

      {/* Card Detail Modal */}
      {editingCard && (
        <div
          className="fixed inset-0 z-50 bg-black/75 backdrop-blur-md flex items-center justify-center p-4"
          onClick={() => setEditingCardId(null)}
        >
          <div
            className="w-full max-w-xl glass-card p-6 flex flex-col gap-4 border border-white/15 max-h-[88vh] overflow-y-auto"
            style={{ background: 'rgba(13, 17, 26, 0.97)' }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between gap-2">
              <input
                value={draftTitle}
                onChange={(e) => setDraftTitle(e.target.value)}
                className="flex-1 bg-transparent text-lg font-bold text-white outline-none border-b border-transparent focus:border-white/20 pb-1"
              />
              <button
                onClick={() => setEditingCardId(null)}
                className="p-1.5 rounded-lg bg-white/[0.06] hover:bg-white/[0.12] cursor-pointer"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="text-[11px] text-[#8b95b0] block mb-1">Priorytet</label>
                <select
                  value={draftPriority}
                  onChange={(e) => setDraftPriority(e.target.value)}
                  className="w-full px-3 py-2 rounded-xl bg-white/[0.06] border border-white/10 text-xs text-white outline-none"
                >
                  <option value="low">Niski</option>
                  <option value="medium">Średni</option>
                  <option value="high">Wysoki</option>
                </select>
              </div>
              <div>
                <label className="text-[11px] text-[#8b95b0] block mb-1">Termin (opcjonalnie)</label>
                <input
                  type="date"
                  value={draftDue}
                  onChange={(e) => setDraftDue(e.target.value)}
                  className="w-full px-3 py-2 rounded-xl bg-white/[0.06] border border-white/10 text-xs text-white outline-none"
                />
              </div>
            </div>

            {/* Labels */}
            <div>
              <label className="text-[11px] text-[#8b95b0] flex items-center gap-1 mb-1.5">
                <Tag className="w-3 h-3" /> Etykiety
              </label>
              <div className="flex flex-wrap gap-1.5">
                {LABEL_PRESETS.map((lb) => {
                  const active = draftLabels.includes(lb);
                  return (
                    <button
                      key={lb}
                      onClick={() => toggleLabel(lb)}
                      className={`px-2.5 py-1 rounded-lg text-[11px] font-semibold cursor-pointer border transition ${
                        active
                          ? 'accent-pill'
                          : 'bg-white/[0.04] border-white/10 text-[#9aa4bf] hover:text-white'
                      }`}
                    >
                      {lb}
                    </button>
                  );
                })}
              </div>
            </div>

            {/* Description */}
            <div>
              <label className="text-[11px] text-[#8b95b0] block mb-1">Opis / notatki</label>
              <textarea
                value={draftDesc}
                onChange={(e) => setDraftDesc(e.target.value)}
                rows={3}
                placeholder="Dodaj szczegóły zadania..."
                className="w-full px-3 py-2 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white placeholder-[#64748b] outline-none resize-none"
              />
            </div>

            {/* Subtasks Checklist */}
            <div className="flex flex-col gap-2">
              <label className="text-[11px] text-[#8b95b0] font-semibold">
                Checklista podzadań ({editingCard.subtasks.filter((s) => s.done).length}/
                {editingCard.subtasks.length})
              </label>

              <div className="flex flex-col gap-1.5">
                {editingCard.subtasks.map((sub) => (
                  <div
                    key={sub.id}
                    className="flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-lg bg-white/[0.03] border border-white/[0.06]"
                  >
                    <button
                      onClick={async () => {
                        await api.toggleKanbanSubtask(sub.id, !sub.done);
                        await onRefresh();
                      }}
                      className="flex items-center gap-2 text-xs text-left flex-1 cursor-pointer"
                    >
                      {sub.done ? (
                        <CheckSquare className="w-4 h-4 text-emerald-400 shrink-0" />
                      ) : (
                        <Square className="w-4 h-4 text-[#64748b] shrink-0" />
                      )}
                      <span className={sub.done ? 'line-through text-[#64748b]' : 'text-white'}>
                        {sub.title}
                      </span>
                    </button>
                    <button
                      onClick={async () => {
                        await api.deleteKanbanSubtask(sub.id);
                        await onRefresh();
                      }}
                      className="text-[#64748b] hover:text-rose-400 cursor-pointer"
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
                  className="flex-1 px-3 py-1.5 rounded-lg bg-white/[0.05] border border-white/10 text-xs text-white placeholder-[#64748b] outline-none"
                />
                <button
                  onClick={handleAddSubtask}
                  className="px-3 py-1.5 rounded-lg bg-white/[0.08] hover:bg-white/[0.14] text-xs font-semibold text-white cursor-pointer"
                >
                  + Dodaj
                </button>
              </div>
            </div>

            {/* Actions */}
            <div className="flex items-center justify-between pt-3 border-t border-white/[0.08]">
              <button
                onClick={handleDeleteCard}
                className="px-3 py-2 rounded-xl bg-rose-500/15 hover:bg-rose-500/25 border border-rose-500/35 text-rose-200 text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
              >
                <Trash2 className="w-3.5 h-3.5" />
                Usuń kartę
              </button>
              <button
                onClick={handleSaveCard}
                className="px-5 py-2 rounded-xl accent-bg text-white text-xs font-bold cursor-pointer shadow-sm"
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
